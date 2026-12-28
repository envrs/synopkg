use super::get_javascript_contents;

#[test]
fn script_reads_path_from_argv_not_interpolation() {
  let script = get_javascript_contents();
  assert!(script.contains("process.argv.at(-1)"));
  assert!(script.contains("pathToFileURL(filePath).href"));
  assert!(script.contains("require(filePath)"));
  assert!(!script.contains("/home/khulnasoft"));
  assert!(!script.contains("C:\\\\Users"));
}

#[test]
fn script_accepts_empty_plain_object() {
  let script = get_javascript_contents();
  assert!(script.contains("function isPlainObject"));
  assert!(!script.contains("Object.keys(value).length > 0"));
}
