use crate::group_selector::pattern_matcher::PatternMatcher;

fn p(pattern: &str) -> PatternMatcher {
  PatternMatcher::try_from_pattern(pattern).unwrap()
}

#[test]
fn from_pattern_exact() {
  let matcher = p("react");
  assert!(matches!(matcher, PatternMatcher::Exact(_)));
  assert!(matcher.is_match("react"));
  assert!(!matcher.is_match("react-dom"));
  assert!(!matcher.is_match("preact"));
}

#[test]
fn from_pattern_prefix_with_slash_star_star() {
  let matcher = p("@aws-sdk/**");
  assert!(matches!(matcher, PatternMatcher::Prefix(_)));
  assert!(matcher.is_match("@aws-sdk/client-s3"));
  assert!(matcher.is_match("@aws-sdk/client-dynamodb"));
  assert!(!matcher.is_match("@aws-sdk"));
  assert!(!matcher.is_match("@aws"));
  assert!(!matcher.is_match("aws-sdk"));
}

#[test]
fn from_pattern_prefix_scoped_package() {
  let matcher = p("@types/**");
  assert!(matches!(matcher, PatternMatcher::Prefix(_)));
  assert!(matcher.is_match("@types/node"));
  assert!(matcher.is_match("@types/react"));
  assert!(!matcher.is_match("@types"));
  assert!(!matcher.is_match("types/node"));
}

#[test]
fn from_pattern_suffix_with_star_star_slash() {
  let matcher = p("**-loader");
  assert!(matches!(matcher, PatternMatcher::Suffix(_)));
  assert!(matcher.is_match("css-loader"));
  assert!(matcher.is_match("style-loader"));
  assert!(matcher.is_match("webpack-dev-loader"));
  assert!(!matcher.is_match("loader"));
  assert!(!matcher.is_match("css"));
}

#[test]
fn from_pattern_suffix_with_star_star() {
  let matcher = p("**-test");
  assert!(matches!(matcher, PatternMatcher::Suffix(_)));
  assert!(matcher.is_match("my-test"));
  assert!(matcher.is_match("another-test"));
  assert!(!matcher.is_match("test"));
}

#[test]
fn from_pattern_star_star_slash_matches_only_at_a_path_boundary() {
  let matcher = p("**/zoo");
  assert!(matches!(matcher, PatternMatcher::PathSuffix(_)));
  assert!(matcher.is_match("zoo"));
  assert!(matcher.is_match("@scope/zoo"));
  assert!(matcher.is_match("qar/zoo"));
  assert!(matcher.is_match("a/b/zoo"));
  assert!(!matcher.is_match("kazoo"));
  assert!(!matcher.is_match("@scope/kazoo"));
  assert!(!matcher.is_match("zoo/qar"));
}

#[test]
fn from_pattern_glob_complex() {
  let matcher = p("**/test/**");
  assert!(matches!(matcher, PatternMatcher::Glob(_)));
  assert!(matcher.is_match("foo/test/bar"));
  assert!(matcher.is_match("test/bar"));
  assert!(!matcher.is_match("test"));
}

#[test]
fn from_pattern_glob_with_question_mark() {
  let matcher = p("react?");
  assert!(matches!(matcher, PatternMatcher::Glob(_)));
  assert!(matcher.is_match("reacta"));
  assert!(matcher.is_match("react1"));
  assert!(!matcher.is_match("react"));
  assert!(!matcher.is_match("reactab"));
}

#[test]
fn from_pattern_glob_with_brackets() {
  let matcher = p("react[0-9]");
  assert!(matches!(matcher, PatternMatcher::Glob(_)));
  assert!(matcher.is_match("react1"));
  assert!(matcher.is_match("react9"));
  assert!(!matcher.is_match("react"));
  assert!(!matcher.is_match("reacta"));
}

#[test]
fn from_pattern_prefix_with_wildcard_in_prefix_falls_back_to_glob() {
  let matcher = p("@*/client/**");
  assert!(matches!(matcher, PatternMatcher::Glob(_)));
}

#[test]
fn from_pattern_suffix_with_wildcard_in_suffix_falls_back_to_glob() {
  let matcher = p("**/*-loader");
  assert!(matches!(matcher, PatternMatcher::Glob(_)));
}

#[test]
fn is_match_handles_empty_strings() {
  let exact = p("react");
  assert!(!exact.is_match(""));

  let prefix = p("@aws/**");
  assert!(!prefix.is_match(""));

  let suffix = p("**-loader");
  assert!(!suffix.is_match(""));
}

#[test]
fn try_from_pattern_returns_invalid_glob_errors() {
  assert!(PatternMatcher::try_from_pattern("react[").is_err());
  assert!(PatternMatcher::try_from_pattern("[").is_err());
  assert!(PatternMatcher::try_from_pattern("[z-a]").is_err());
}

#[test]
fn debug_formats_each_matcher_variant() {
  let cases = [
    (p("react"), "Exact(\"react\")"),
    (p("@scope/**"), "Prefix(\"@scope/\")"),
    (p("**-loader"), "Suffix(\"-loader\")"),
    (p("**/zoo"), "PathSuffix(\"zoo\")"),
    (p("react?"), "Glob(...)"),
  ];

  for (matcher, expected) in cases {
    assert_eq!(format!("{matcher:?}"), expected);
  }
}
