use {
  crate::specifier::Specifier,
  std::{
    collections::{HashMap, HashSet},
    rc::Rc,
  },
};

#[test]
fn specifier_eq_by_raw_string() {
  let a = Specifier::new("^1.2.3");
  let b = Specifier::new("^1.2.3");
  assert_eq!(a, b);
  assert!(Rc::ptr_eq(&a, &b));
}

#[test]
fn specifier_neq_when_raw_differs() {
  let a = Specifier::new("^1.2.3");
  let b = Specifier::new("^1.2.4");
  assert_ne!(a, b);
}

#[test]
#[allow(clippy::mutable_key_type)]
fn specifier_hash_consistent_with_eq() {
  let a = Specifier::new("^1.2.3");
  let b = Specifier::new("^1.2.3");
  let mut map: HashMap<Rc<Specifier>, &str> = HashMap::new();
  map.insert(a, "first");
  assert_eq!(map.get(&b), Some(&"first"));
}

#[test]
#[allow(clippy::mutable_key_type)]
fn specifier_in_hashset() {
  let mut set: HashSet<Rc<Specifier>> = HashSet::new();
  set.insert(Specifier::new("1.0.0"));
  set.insert(Specifier::new("1.0.0"));
  set.insert(Specifier::new("2.0.0"));
  assert_eq!(set.len(), 2);
}

#[test]
#[allow(clippy::mutable_key_type)]
fn specifier_none_hashes() {
  let a = Specifier::new("");
  let b = Specifier::new("");
  let mut set: HashSet<Rc<Specifier>> = HashSet::new();
  set.insert(a);
  assert!(set.contains(&b));
  assert!(matches!(*b, Specifier::None));
}

/// `Specifier::eq` compares raw strings, so the inner `PartialEq` impls of
/// `Latest`, `Major` and `Minor` are only exercised by comparing the payloads
/// of uncached specifiers directly.
#[test]
fn uncached_shorthand_and_latest_payloads_compare_by_raw() {
  let Specifier::Latest(a) = Specifier::create("*") else {
    panic!("expected Latest")
  };
  let Specifier::Latest(b) = Specifier::create("latest") else {
    panic!("expected Latest")
  };
  assert_ne!(a, b);
  let Specifier::Latest(c) = Specifier::create("*") else {
    panic!("expected Latest")
  };
  assert_eq!(a, c);

  let Specifier::Major(a) = Specifier::create("1") else {
    panic!("expected Major")
  };
  let Specifier::Major(b) = Specifier::create("2") else {
    panic!("expected Major")
  };
  assert_ne!(a, b);
  let Specifier::Major(c) = Specifier::create("1") else {
    panic!("expected Major")
  };
  assert_eq!(a, c);

  let Specifier::Minor(a) = Specifier::create("1.2") else {
    panic!("expected Minor")
  };
  let Specifier::Minor(b) = Specifier::create("1.3") else {
    panic!("expected Minor")
  };
  assert_ne!(a, b);
  let Specifier::Minor(c) = Specifier::create("1.2") else {
    panic!("expected Minor")
  };
  assert_eq!(a, c);
}
