use {
  crate::{specifier::Specifier, test::builder::TestBuilder},
  serde_json::json,
};

fn package_link_context(link: &str) -> crate::context::Context {
  TestBuilder::new()
    .with_packages(vec![
      json!({
        "name": "pkg-a",
        "version": "1.0.0",
        "dependencies": { "pkg-b": link }
      }),
      json!({
        "name": "pkg-b",
        "version": "1.0.0"
      }),
    ])
    .build()
}

#[test]
fn relative_link_resolves_to_local_package() {
  let ctx = package_link_context("link:../pkg-b");
  let linked = ctx
    .instances
    .iter()
    .find(|instance| matches!(&*instance.descriptor.specifier, Specifier::Link(_)))
    .unwrap();
  let local = ctx
    .instances
    .iter()
    .find(|instance| instance.is_local_instance && instance.descriptor.name == "pkg-b")
    .unwrap();

  assert!(linked.link_resolves_to_local_package(local, &ctx.sources.all, &ctx.disk));
}

#[test]
fn link_to_a_different_package_does_not_match() {
  let ctx = package_link_context("link:../another-package");
  let linked = ctx
    .instances
    .iter()
    .find(|instance| matches!(&*instance.descriptor.specifier, Specifier::Link(_)))
    .unwrap();
  let local = ctx
    .instances
    .iter()
    .find(|instance| instance.is_local_instance && instance.descriptor.name == "pkg-b")
    .unwrap();

  assert!(!linked.link_resolves_to_local_package(local, &ctx.sources.all, &ctx.disk));
}

#[test]
fn non_link_specifier_does_not_resolve() {
  let ctx = package_link_context("1.0.0");
  let dependency = ctx
    .instances
    .iter()
    .find(|instance| instance.descriptor.name == "pkg-b" && !instance.is_local_instance)
    .unwrap();
  let local = ctx
    .instances
    .iter()
    .find(|instance| instance.is_local_instance && instance.descriptor.name == "pkg-b")
    .unwrap();

  assert!(!dependency.link_resolves_to_local_package(local, &ctx.sources.all, &ctx.disk));
}

#[test]
fn catalog_link_does_not_resolve_to_a_local_package() {
  let ctx = TestBuilder::new()
    .with_pnpm_catalogs("catalog:\n  pkg-b: link:../pkg-b\n")
    .with_packages(vec![json!({
      "name": "pkg-b",
      "version": "1.0.0"
    })])
    .build();
  let linked_catalog_entry = ctx
    .instances
    .iter()
    .find(|instance| instance.is_catalog_instance() && matches!(&*instance.descriptor.specifier, Specifier::Link(_)))
    .unwrap();
  let local = ctx
    .instances
    .iter()
    .find(|instance| instance.is_local_instance && instance.descriptor.name == "pkg-b")
    .unwrap();

  assert!(!linked_catalog_entry.link_resolves_to_local_package(local, &ctx.sources.all, &ctx.disk));
}

#[test]
fn a_local_instance_from_a_non_package_source_does_not_resolve() {
  let ctx = package_link_context("link:../pkg-b");
  let linked = ctx
    .instances
    .iter()
    .find(|instance| matches!(&*instance.descriptor.specifier, Specifier::Link(_)))
    .unwrap();
  let local = ctx
    .instances
    .iter()
    .find(|instance| instance.is_local_instance && instance.descriptor.name == "pkg-b")
    .unwrap();

  // Keep the consuming instance's source as a package, but make the local
  // instance's source a yaml file so it has no package.json directory.
  let mut sources: Vec<crate::source::Source> = (0..ctx.sources.all.len()).map(|_| crate::source::Source::PnpmYaml).collect();
  sources[linked.source_idx().0] = crate::source::Source::Package {
    file_idx: 0,
    name: "pkg-a".to_string(),
    formatting_mismatches: vec![],
  };
  assert!(!linked.link_resolves_to_local_package(local, &sources, &ctx.disk));
}
