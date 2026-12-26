use {
  super::{NODE_TIMEOUT, run, run_with_timeout, wait_with_timeout},
  crate::disk::NodeJsError,
  std::{
    path::Path,
    process::{Command, Stdio},
    time::Duration,
  },
};

fn manifest_dir() -> &'static Path {
  Path::new(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn a_process_which_never_prints_a_result_times_out() {
  let result = run_with_timeout(
    manifest_dir(),
    &["--eval", "setTimeout(() => console.log('late'), 60000)"],
    Duration::from_millis(150),
  );
  match result {
    Err(NodeJsError::TimedOut(secs)) => assert_eq!(secs, 0),
    other => panic!("expected TimedOut, got {other:?}"),
  }
}

#[test]
fn wait_with_timeout_kills_and_reaps_a_hanging_child() {
  let mut child = Command::new("node")
    .args(["--eval", "setTimeout(() => {}, 60000)"])
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()
    .expect("spawn node");

  let result = wait_with_timeout(&mut child, Duration::from_millis(50));
  match result {
    Err(NodeJsError::TimedOut(secs)) => assert_eq!(secs, 0),
    other => panic!("expected TimedOut, got {other:?}"),
  }
  assert!(child.try_wait().expect("child was reaped").is_some());
}

#[test]
fn wait_with_timeout_returns_the_status_of_a_finished_child() {
  let mut child = Command::new("node")
    .args(["--eval", ""])
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()
    .expect("spawn node");

  assert!(wait_with_timeout(&mut child, Duration::from_secs(10)).expect("waited").success());
}

#[test]
fn the_default_timeout_is_still_thirty_seconds() {
  assert_eq!(NODE_TIMEOUT, Duration::from_secs(30));
  assert_eq!(run(manifest_dir(), &["--eval", ""]).unwrap(), "");
}
