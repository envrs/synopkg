use {
  super::*,
  crate::disk::PackageJsonRead,
  serde_json::json,
  std::sync::atomic::{AtomicUsize, Ordering},
};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

struct TempDir(PathBuf);

impl TempDir {
  fn new(name: &str) -> Self {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!("synopkg-io-{name}-{}-{id}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("create temp dir");
    Self(root)
  }

  fn path(&self) -> &Path {
    &self.0
  }
}

impl Drop for TempDir {
  fn drop(&mut self) {
    let _ = fs::remove_dir_all(&self.0);
  }
}

#[test]
fn live_disk_io_finds_package_jsons_and_honours_gitignore() {
  let dir = TempDir::new("find");
  let root = dir.path();
  fs::write(root.join(".gitignore"), "ignored/\n").unwrap();
  for path in [
    "package.json",
    "packages/a/package.json",
    "packages/b/package.json",
    "ignored/package.json",
  ] {
    let full = root.join(path);
    fs::create_dir_all(full.parent().unwrap()).unwrap();
    fs::write(full, "{}").unwrap();
  }

  let io = LiveDiskIo::new();
  let mut found = io.find_package_jsons(root, &["**/package.json".to_string()]);
  found.sort();
  let mut expected: Vec<PathBuf> = ["package.json", "packages/a/package.json", "packages/b/package.json"]
    .iter()
    .map(|p| root.join(p))
    .collect();
  expected.sort();
  assert_eq!(found, expected);
}

#[test]
fn live_disk_io_finds_and_reads_every_matching_package_json() {
  let dir = TempDir::new("find-and-read");
  let root = dir.path();
  fs::write(root.join("package.json"), r#"{"name":"root"}"#).unwrap();
  fs::create_dir_all(root.join("packages/a")).unwrap();
  fs::write(root.join("packages/a/package.json"), r#"{"name":"a"}"#).unwrap();

  let io = LiveDiskIo::new();
  let found = io.find_and_read_package_jsons(root, &["**/package.json".to_string()], None);
  assert_eq!(found.paths.len(), 2);
  assert_eq!(found.reads.len(), 2);
  assert!(found.reads.iter().all(|read| matches!(read, PackageJsonRead::Parsed(_))));
}

#[test]
fn live_disk_io_reads_bytes_text_json_and_yaml() {
  let dir = TempDir::new("reads");
  let root = dir.path();
  let missing = root.join("missing.json");
  let text = root.join("text.txt");
  let json = root.join("data.json");
  let yaml = root.join("data.yaml");
  let typed = root.join("typed.yaml");
  let bad_json = root.join("bad.json");
  let bad_yaml = root.join("bad.yaml");
  fs::write(&text, "hello").unwrap();
  fs::write(&json, r#"{"a":1}"#).unwrap();
  fs::write(&yaml, "a: 1\n").unwrap();
  fs::write(&typed, "a: 1\n").unwrap();
  fs::write(&bad_json, "not json").unwrap();
  fs::write(&bad_yaml, "a: [\n").unwrap();

  let io = LiveDiskIo::new();
  assert!(!io.path_exists(&missing));
  assert!(io.path_exists(&text));
  assert!(io.read_bytes(&missing).is_none());
  assert_eq!(io.read_bytes(&text).unwrap().unwrap(), b"hello");
  assert!(io.read_textfile(&missing).is_none());
  assert_eq!(io.read_textfile(&text).unwrap().unwrap().contents, "hello");
  assert!(io.read_json_file::<serde_json::Value>(&missing).is_none());
  assert_eq!(
    io.read_json_file::<serde_json::Value>(&json).unwrap().unwrap().contents,
    json!({"a": 1})
  );
  assert!(matches!(
    io.read_json_file::<serde_json::Value>(&bad_json),
    Some(Err(DiskIoError::JsonParse(_)))
  ));
  assert!(io.read_yaml_file(&missing).is_none());
  assert!(io.read_yaml_file(&yaml).unwrap().is_ok());
  assert!(matches!(io.read_yaml_file(&bad_yaml), Some(Err(DiskIoError::YamlParse(_)))));
  assert!(io.read_yaml_typed::<serde_json::Value>(&missing).is_none());
  assert_eq!(
    io.read_yaml_typed::<serde_json::Value>(&typed).unwrap().unwrap().contents,
    json!({"a": 1})
  );
  assert!(matches!(
    io.read_yaml_typed::<serde_json::Value>(&bad_yaml),
    Some(Err(DiskIoError::YamlParse(_)))
  ));
}

#[test]
fn live_disk_io_writes_bytes_creating_parents_and_following_symlinks() {
  let dir = TempDir::new("write-bytes");
  let root = dir.path();
  let io = LiveDiskIo::new();

  let nested = root.join("a/b/c.txt");
  io.write_bytes(&nested, b"created").unwrap();
  assert_eq!(fs::read(&nested).unwrap(), b"created");

  let target = root.join("target.txt");
  fs::write(&target, b"before").unwrap();
  let link = root.join("link.txt");
  #[cfg(unix)]
  std::os::unix::fs::symlink(&target, &link).unwrap();
  #[cfg(windows)]
  std::os::windows::fs::symlink_file(&target, &link).unwrap();

  io.write_bytes(&link, b"through").unwrap();
  assert_eq!(fs::read(&target).unwrap(), b"through");
  assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
}

#[test]
fn live_disk_io_writes_pretty_json_files() {
  let dir = TempDir::new("write-json");
  let io = LiveDiskIo::new();
  let path = dir.path().join("nested/package.json");
  let file = File {
    filepath: path.clone(),
    formatting: Default::default(),
    contents: json!({"name": "pkg"}),
    dirty: false,
  };
  io.write_json_file(&file).unwrap();
  let written = fs::read_to_string(&path).unwrap();
  assert_eq!(serde_json::from_str::<serde_json::Value>(&written).unwrap(), json!({"name": "pkg"}));
  assert!(written.contains("  \"name\""), "expected indented JSON: {written}");
}

#[test]
fn atomic_write_surfaces_temp_write_failures() {
  let dir = TempDir::new("temp-fail");
  let readonly = dir.path().join("readonly");
  fs::create_dir(&readonly).unwrap();
  #[cfg(unix)]
  {
    use std::os::unix::fs::PermissionsExt;
    let mut perms = fs::metadata(&readonly).unwrap().permissions();
    perms.set_mode(0o555);
    fs::set_permissions(&readonly, perms.clone()).unwrap();
    let result = LiveDiskIo::new().write_bytes(&readonly.join("out.txt"), b"x");
    assert!(matches!(result, Err(DiskIoError::FileWrite(_))), "{result:?}");
    perms.set_mode(0o755);
    fs::set_permissions(&readonly, perms).unwrap();
  }
}
