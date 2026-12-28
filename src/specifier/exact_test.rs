use crate::specifier::{Specifier, exact::Exact};

#[test]
fn leading_equals_is_accepted_and_preserved() {
  let Specifier::Exact(exact) = Exact::create("=1.2.3") else {
    panic!("expected an exact version");
  };

  assert_eq!(exact.raw, "=1.2.3");
  assert_eq!(*exact.node_version, node_semver::Version::parse("1.2.3").unwrap());
  assert_eq!(*exact.node_range, node_semver::Range::parse("1.2.3").unwrap());
}

#[test]
fn invalid_version_is_unsupported() {
  assert!(matches!(Exact::create("=not-a-version"), Specifier::Unsupported(value) if value == "=not-a-version"));
}
