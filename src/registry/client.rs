#[cfg(test)]
#[path = "client_test.rs"]
mod client_test;

use {
  crate::dependency::UpdateUrl,
  log::debug,
  reqwest::{
    Client, ClientBuilder, StatusCode,
    header::{ACCEPT, AUTHORIZATION},
  },
  serde::{Deserialize, Serialize},
  serde_json::Value,
  std::{
    collections::{BTreeMap, HashMap},
    sync::{Arc, Mutex},
    time::Duration,
  },
  thiserror::Error,
  tokio::sync::OnceCell,
};

#[derive(Error, Debug)]
pub enum RegistryError {
  #[error("Failed to fetch package '{url}': {source}")]
  FetchError {
    url: String,
    kind: TransportKind,
    #[source]
    source: Box<dyn std::error::Error + Send + Sync>,
  },

  #[error("HTTP error for package '{url}': {status}")]
  HttpError { url: String, status: StatusCode },
}

/// Why a request got no status to act on
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportKind {
  Connect,
  Timeout,
  RedirectRefused,
  /// A 200 whose body is not a package
  BadResponse,
  Other,
}

/// Registry responses such as https://registry.npmjs.org/colors
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PackageMeta {
  pub name: String,
  pub versions: BTreeMap<String, Value>,
  /// Per-version publish timestamps (ISO 8601). Also contains
  /// non-version keys `created` / `modified` which we ignore.
  #[serde(default)]
  pub time: BTreeMap<String, String>,
}

/// All available versions of a package from the npm registry
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AllPackageVersions {
  pub name: String,
  pub versions: Vec<String>,
  /// Map of version → ISO 8601 publish timestamp. May be empty if the
  /// registry response did not include `time`.
  #[serde(default)]
  pub times: HashMap<String, String>,
}

/// A trait defining the interface for a registry client
#[async_trait::async_trait]
pub trait RegistryClient: std::fmt::Debug + Send + Sync {
  /// Fetch every published version of `update_url`. Implementations are
  /// free to satisfy hits from a cache (see `CachedRegistryClient`).
  async fn fetch(&self, update_url: &UpdateUrl) -> Result<Arc<AllPackageVersions>, RegistryError>;
}

/// The real implementation of `RegistryClient` which makes network
/// requests against the npm registry. Pure HTTP — caching is layered on
/// via `CachedRegistryClient`. Sends only the auth it is given.
#[derive(Debug)]
pub struct LiveRegistryClient {
  /// Taken by the first request, so runs that never fetch skip loading the native cert store
  builder: Mutex<Option<ClientBuilder>>,
  client: OnceCell<Result<Client, Arc<reqwest::Error>>>,
}

pub(super) fn is_deprecated_version(metadata: &Value) -> bool {
  match metadata.get("deprecated") {
    None => false,
    Some(Value::Bool(false)) | Some(Value::Null) => false,
    Some(Value::String(s)) if s.is_empty() => false,
    Some(_) => true,
  }
}

pub(super) fn package_meta_to_versions(package_meta: PackageMeta) -> AllPackageVersions {
  let versions: Vec<String> = package_meta
    .versions
    .into_iter()
    .filter(|(_, metadata)| !is_deprecated_version(metadata))
    .map(|(version, _)| version)
    .collect();
  let times = package_meta
    .time
    .into_iter()
    .filter(|(k, _)| k != "created" && k != "modified")
    .collect();
  AllPackageVersions {
    name: package_meta.name,
    versions,
    times,
  }
}

#[async_trait::async_trait]
impl RegistryClient for LiveRegistryClient {
  async fn fetch(&self, update_url: &UpdateUrl) -> Result<Arc<AllPackageVersions>, RegistryError> {
    let client = self.client().await.as_ref().map_err(|err| RegistryError::FetchError {
      url: update_url.url.to_string(),
      kind: TransportKind::Other,
      source: Box::new(Arc::clone(err)),
    })?;

    let max_attempts = 3usize;
    for attempt in 0..max_attempts {
      let mut request = client.get(update_url.url.clone()).header(ACCEPT, "application/json");
      if let Some(auth) = &update_url.auth {
        let value = auth.header_value().map_err(|err| RegistryError::FetchError {
          url: update_url.url.to_string(),
          kind: TransportKind::Other,
          source: Box::new(err),
        })?;
        request = request.header(AUTHORIZATION, value);
      }
      debug!("GET {} (attempt {}/{})", redacted_url(&update_url.url), attempt + 1, max_attempts);
      let result = request.send().await;
      match result {
        Ok(res) => {
          let status = res.status();
          if status == StatusCode::OK {
            if let Some(len) = res.content_length()
              && len > 32 * 1024 * 1024
            {
              return Err(RegistryError::FetchError {
                url: update_url.url.to_string(),
                kind: TransportKind::BadResponse,
                source: Box::new(std::io::Error::other(format!("registry response too large: {len} bytes"))),
              });
            }
            match res.json::<PackageMeta>().await {
              Ok(package_meta) => return Ok(Arc::new(package_meta_to_versions(package_meta))),
              Err(err) => {
                let kind = transport_kind(&err);
                if attempt + 1 < max_attempts && matches!(kind, TransportKind::Timeout | TransportKind::Connect) {
                  tokio::time::sleep(Duration::from_millis(200 * (attempt as u64 + 1))).await;
                  continue;
                }
                return Err(RegistryError::FetchError {
                  url: update_url.url.to_string(),
                  kind,
                  source: Box::new(err),
                });
              }
            }
          }

          let retryable = matches!(status.as_u16(), 429 | 500 | 502 | 503 | 504);
          if retryable && attempt + 1 < max_attempts {
            tokio::time::sleep(Duration::from_millis(200 * (attempt as u64 + 1))).await;
            continue;
          }
          return Err(RegistryError::HttpError {
            url: update_url.url.to_string(),
            status,
          });
        }
        Err(err) => {
          let kind = transport_kind(&err);
          let retryable = matches!(kind, TransportKind::Timeout | TransportKind::Connect);
          if retryable && attempt + 1 < max_attempts {
            tokio::time::sleep(Duration::from_millis(200 * (attempt as u64 + 1))).await;
            continue;
          }
          return Err(RegistryError::FetchError {
            url: update_url.url.to_string(),
            kind,
            source: Box::new(err),
          });
        }
      }
    }

    Err(RegistryError::FetchError {
      url: update_url.url.to_string(),
      kind: TransportKind::Other,
      source: Box::new(std::io::Error::other("registry request failed after retries")),
    })
  }
}

impl LiveRegistryClient {
  pub fn new() -> Self {
    Self::with_builder(Client::builder())
  }

  pub fn with_builder(builder: ClientBuilder) -> Self {
    LiveRegistryClient {
      builder: Mutex::new(Some(builder)),
      client: OnceCell::new(),
    }
  }

  async fn client(&self) -> &Result<Client, Arc<reqwest::Error>> {
    self
      .client
      .get_or_init(|| async {
        let builder = self
          .builder
          .lock()
          .ok()
          .and_then(|mut builder| builder.take())
          .unwrap_or_else(Client::builder);
        configure(builder).build().map_err(Arc::new)
      })
      .await
  }
}

/// Settings every client built here must have
fn configure(builder: ClientBuilder) -> ClientBuilder {
  builder
    .connect_timeout(Duration::from_secs(5))
    // Per read, so a large packument that is still arriving is not cut off.
    .read_timeout(Duration::from_secs(30))
    // Overall cap, so a server sending a byte at a time cannot hang `update`.
    .timeout(Duration::from_secs(300))
}

fn redacted_url(url: &reqwest::Url) -> String {
  let mut url = url.clone();
  let _ = url.set_username("");
  let _ = url.set_password(None);
  url.set_query(None);
  url.set_fragment(None);
  url.to_string()
}

/// A timeout is checked first, as one while connecting or reading the body is also a connect or body error
fn transport_kind(err: &reqwest::Error) -> TransportKind {
  match err {
    err if err.is_redirect() => TransportKind::RedirectRefused,
    err if err.is_timeout() => TransportKind::Timeout,
    err if err.is_connect() => TransportKind::Connect,
    err if err.is_body() || err.is_decode() => TransportKind::BadResponse,
    _ => TransportKind::Other,
  }
}
