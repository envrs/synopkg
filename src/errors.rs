use {
  crate::{context::ContextError, disk::DiskIoError, rcfile::from_disk::RcfileError, registry::config::LoadError},
  itertools::Itertools,
  std::{fmt, path::PathBuf},
  thiserror::Error,
};

#[derive(Debug, Error)]
pub struct UnsupportedConfigErrors(pub Vec<UnsupportedConfigError>);

impl fmt::Display for UnsupportedConfigErrors {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    for (i, e) in self.0.iter().enumerate() {
      if i > 0 {
        writeln!(f)?;
      }
      write!(f, "{e}")?;
    }
    Ok(())
  }
}

/// Every dirty file which could not be written.
#[derive(Debug, Error)]
pub struct WriteErrors(pub Vec<WriteError>);

impl fmt::Display for WriteErrors {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}", self.0.iter().join("\n"))
  }
}

#[derive(Debug)]
pub struct WriteError {
  pub path: PathBuf,
  pub error: DiskIoError,
}

impl fmt::Display for WriteError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let path = self.path.display();
    match &self.error {
      DiskIoError::FileWrite(err) => write!(f, "Failed to write {path}: {err}"),
      err => write!(f, "{path}: {err}"),
    }
  }
}

#[derive(Debug, Error)]
pub enum UnsupportedConfigError {
  #[error("Config property '{property}' is deprecated\n{hint}")]
  DeprecatedProperty { property: String, hint: String },
  #[error("dependencyType '{name}' does not match any built-in or custom types")]
  InvalidDependencyType { name: String },
  #[error("maxConcurrentRequests must be at least 1")]
  InvalidMaxConcurrentRequests,
  #[error("Invalid semver group: must have isDisabled, isIgnored, or range")]
  InvalidSemverGroup,
  #[error("Invalid update group: must have isIgnored or target")]
  InvalidUpdateGroup,
  #[error("Unrecognised version group policy: '{0}'")]
  InvalidVersionGroupPolicy(String),
  #[error("severity key '{key}' is not valid on a {group_type} group at {path}. Permitted: {}.", permitted.join(", "))]
  InvalidSeverityKey {
    path: String,
    group_type: String,
    key: String,
    permitted: Vec<&'static str>,
  },
  #[error("customTypes.<name>.source: '{value}' is not a recognised source.\nUse 'PackageJson' or 'PnpmWorkspace'.")]
  InvalidSource { value: String },
  #[error(
    "customTypes.{name}.strategy: '{value}' is not a recognised strategy.\nUse 'name@version', 'name~version', 'version' or 'versionsByName'."
  )]
  InvalidStrategy { name: String, value: String },
  #[error("customTypes.{name} collides with a built-in dependency type name")]
  CustomTypeNameCollision { name: String },
  #[error("customTypes.{name}.namePath is required when strategy is 'name~version'.")]
  MissingNamePath { name: String },
  #[error("Invalid glob pattern '{pattern}': {error}")]
  InvalidGlobPattern { pattern: String, error: String },
  #[error("indent must contain only spaces or tabs and be at most 16 characters")]
  InvalidIndent,
  #[error("Config property '{path}' is not recognised")]
  UnrecognisedProperty { path: String },
  #[error("Config property '{path}' is not supported by value groups\n{hint}")]
  UnsupportedValueGroupProperty { path: String, hint: String },
  #[error("valueGroups[{index}].values: '{key}' is not a valid path, {reason}")]
  InvalidValueGroupKey { index: usize, key: String, reason: &'static str },
  #[error("valueGroups[{index}].values.{key}: a key cannot be empty")]
  EmptyKeyInValueGroupValue { index: usize, key: String },
  #[error("valueGroups[{index}] has no values")]
  ValueGroupHasNoValues { index: usize },
}

#[derive(Debug, Error)]
pub enum SynopkgError {
  #[error(transparent)]
  ContextError(ContextError),
  #[error(transparent)]
  DiskIoError(#[from] DiskIoError),
  #[error(transparent)]
  WriteErrors(#[from] WriteErrors),
  #[error("Deprecated command")]
  DeprecatedCommand,
  #[error("Issues found")]
  IssuesFound,
  #[error("Cancelled, no changes written")]
  Cancelled,
  #[error("{0}")]
  CliError(clap::Error),
  #[error("No subcommand specified")]
  NoSubcommand,
  #[error(transparent)]
  UnsupportedConfig(#[from] UnsupportedConfigError),
  #[error(transparent)]
  RcfileError(RcfileError),
  #[error(transparent)]
  RegistryConfigError(LoadError),
  #[error("A registry refused the credentials, or they were not sent")]
  RegistryAuthFailed,
  #[error(
    "Bun catalog blocks were found at both top-level (/catalog or /catalogs/*) and nested under /workspaces (/workspaces/catalog or /workspaces/catalogs/*) in the root package.json. Only one location can be used."
  )]
  BunDualCatalogPath,
  #[error("{0} defines the default catalog twice, as `catalog` and `catalogs.default`; use one or the other")]
  DefaultCatalogDefinedTwice(&'static str),
  #[error("Failed to determine current working directory: {0}")]
  InvalidCwd(String),
}

#[cfg(test)]
mod errors_test {
  use {super::*, std::path::PathBuf};

  #[test]
  fn write_error_formats_file_write_errors_specially() {
    let err = WriteError {
      path: PathBuf::from("/repo/package.json"),
      error: DiskIoError::FileWrite(std::io::Error::other("disk full")),
    };
    let text = err.to_string();
    assert!(text.starts_with("Failed to write /repo/package.json:"), "{text}");
    assert!(text.contains("disk full"), "{text}");
  }

  #[test]
  fn write_error_formats_other_disk_errors_with_the_path() {
    let err = WriteError {
      path: PathBuf::from("/repo/package.json"),
      error: DiskIoError::YamlNotReadBack,
    };
    assert_eq!(
      err.to_string(),
      "/repo/package.json: The edited YAML could not be read back; the file was left unchanged"
    );
  }
}
