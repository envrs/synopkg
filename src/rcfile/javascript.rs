use serde::Deserialize;

#[cfg(test)]
#[path = "javascript_test.rs"]
mod tests;

/// The JSON returned to Rust from JavaScript when evaluating a config file
#[derive(Debug, Deserialize)]
#[serde(tag = "_tag")]
pub enum JsResult {
  #[serde(rename = "Ok")]
  Success { value: String },
  #[serde(rename = "Err")]
  Error {
    #[serde(rename = "importError")]
    import_error: String,
    #[serde(rename = "requireError")]
    require_error: String,
  },
}

/// Static Node.js loader script. The config file path is passed as the last
/// argv argument to avoid string interpolation/injection.
pub fn get_javascript_contents() -> &'static str {
  r#"
    const filePath = process.argv.at(-1);
    import(require('node:url').pathToFileURL(filePath).href)
      .then(findConfig)
      .then((value) => {
        if (isPlainObject(value)) {
          console.log(JSON.stringify({
            _tag: 'Ok',
            value: JSON.stringify(value),
            source: 'import',
          }));
        } else {
          tryRequire('Config expected at default export', filePath);
        }
      })
      .catch((err) => {
        tryRequire(err.stack || err.message || 'Unknown error in import()', filePath);
      });

    function tryRequire(importError, filePath) {
      Promise.resolve(null)
        .then(() => require(filePath))
        .then(findConfig)
        .then((value) => {
          if (isPlainObject(value)) {
            console.log(JSON.stringify({
              _tag: 'Ok',
              value: JSON.stringify(value),
              source: 'require',
            }));
          } else {
            console.log(JSON.stringify({
              _tag: 'Err',
              importError,
              requireError: 'Config expected at module.exports',
            }));
          }
        })
        .catch((err) => {
          console.log(JSON.stringify({
            _tag: 'Err',
            importError,
            requireError: err.stack || err.message || 'Unknown require error'
          }));
        });
    };

    function isPlainObject(value) {
      return value != null && typeof value === 'object' && !Array.isArray(value) && Object.getPrototypeOf(value) === Object.prototype;
    }

    function findConfig(mod) {
      return mod && mod.default && mod.default.default ? mod.default.default : (mod ? mod.default : mod);
    }
    "#
}
