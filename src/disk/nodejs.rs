//! Runs Node.js, which evaluates a JavaScript or TypeScript config file.

use {
  super::NodeJsError,
  std::{
    io::{BufRead, BufReader, Read},
    path::Path,
    process::{Child, Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
  },
};

#[cfg(test)]
#[path = "nodejs_test.rs"]
mod nodejs_test;

/// How a line begins in which the script made by `get_javascript_contents`
/// prints a config file it has loaded: `JSON.stringify` of an object whose
/// first key is `_tag` and has the value `Ok`.
const OK_PREFIX: &[u8] = br#"{"_tag":"Ok","#;

const NODE_TIMEOUT: Duration = Duration::from_secs(30);

fn wait_with_timeout(child: &mut Child, timeout: Duration) -> Result<std::process::ExitStatus, NodeJsError> {
  let start = Instant::now();
  loop {
    if let Some(status) = child.try_wait().map_err(NodeJsError::ExecutionFailed)? {
      return Ok(status);
    }
    if start.elapsed() >= timeout {
      let _ = child.kill();
      let _ = child.wait();
      return Err(NodeJsError::TimedOut(timeout.as_secs()));
    }
    thread::sleep(Duration::from_millis(20));
  }
}

/// Run `node` with `args` in `current_dir` and return what it prints.
///
/// For a successful config result (a single OK JSON line), returns as soon as
/// that line is seen and stops the process rather than waiting for Node.js to
/// exit. For all other cases the process is left to exit and all output is used.
pub(super) fn run(current_dir: &Path, args: &[&str]) -> Result<String, NodeJsError> {
  run_with_timeout(current_dir, args, NODE_TIMEOUT)
}

fn run_with_timeout(current_dir: &Path, args: &[&str], timeout: Duration) -> Result<String, NodeJsError> {
  let mut child = Command::new("node")
    .args(args)
    .current_dir(current_dir)
    .env_remove("NODE_OPTIONS")
    .env_remove("NODE_PATH")
    .stdin(Stdio::null())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
    .map_err(NodeJsError::ExecutionFailed)?;

  let mut stdout = BufReader::new(child.stdout.take().expect("stdout is piped"));
  let mut stderr = child.stderr.take().expect("stderr is piped");

  // Read stderr on another thread so Node.js never blocks on a full pipe.
  let stderr_reader = thread::spawn(move || {
    let mut bytes = Vec::new();
    stderr.read_to_end(&mut bytes).map(|_| bytes)
  });

  // Read stdout on another thread so the main thread can enforce a timeout
  // even when Node hangs before producing output.
  let (tx, rx) = mpsc::channel::<Result<Vec<u8>, std::io::Error>>();
  thread::spawn(move || {
    let mut output = Vec::new();
    let result = stdout.read_until(b'\n', &mut output).and_then(|_| {
      if output.starts_with(OK_PREFIX) && output.ends_with(b"\n") {
        Ok(())
      } else {
        stdout.read_to_end(&mut output).map(|_| ())
      }
    });
    let _ = tx.send(result.map(|_| output));
  });

  let start = Instant::now();
  let output = match rx.recv_timeout(timeout) {
    Ok(Ok(output)) => output,
    Ok(Err(err)) => {
      let _ = child.kill();
      let _ = child.wait();
      let _ = stderr_reader.join();
      return Err(NodeJsError::ExecutionFailed(err));
    }
    Err(_) => {
      let _ = child.kill();
      let _ = child.wait();
      let _ = stderr_reader.join();
      return Err(NodeJsError::TimedOut(timeout.as_secs()));
    }
  };

  if output.starts_with(OK_PREFIX) && output.ends_with(b"\n") {
    let _ = child.kill();
    let _ = child.wait();
    let _ = stderr_reader.join();
    return String::from_utf8(output).map_err(NodeJsError::InvalidUtf8);
  }

  let remaining = timeout.saturating_sub(start.elapsed());
  let status = wait_with_timeout(&mut child, remaining)?;
  let stderr = stderr_reader
    .join()
    .unwrap_or_else(|_| Ok(Vec::new()))
    .map_err(NodeJsError::ExecutionFailed)?;

  if status.success() {
    String::from_utf8(output).map_err(NodeJsError::InvalidUtf8)
  } else {
    let stderr = String::from_utf8_lossy(&stderr).to_string();
    if stderr.contains("experimental-strip-types") {
      Err(NodeJsError::CannotStripTypes)
    } else {
      Err(NodeJsError::ProcessFailed(stderr))
    }
  }
}
