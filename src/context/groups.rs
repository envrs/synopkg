//! The groups of the config file, made ready for instances to be assigned
//! to them.

use {
  super::{Config, ContextError},
  crate::{
    errors::{UnsupportedConfigError, UnsupportedConfigErrors},
    group_selector::GroupSelector,
    rcfile::{Rcfile, from_disk::RcfileError, semver_group::SemverGroup, update_group::UpdateGroup, validate_raw_dep_types},
    sources::Sources,
    version_group::VersionGroup,
  },
  std::mem,
};

/// The groups of the config file, each list in the order its groups are
/// tried: an instance belongs to the first of each kind which it matches.
pub(super) struct Groups {
  pub(super) dependency: Vec<GroupSelector>,
  pub(super) semver: Vec<SemverGroup>,
  pub(super) update: Vec<UpdateGroup>,
  pub(super) version: Vec<VersionGroup>,
}

impl Groups {
  /// Take the groups out of the config file, having checked that they and
  /// the CLI filters name only dependency types which exist.
  pub(super) fn from_config(config: &mut Config, sources: &Sources) -> Result<Self, ContextError> {
    let mut errors = validate_post_discovery(&config.rcfile);

    let dependency = mem::take(&mut config.rcfile.dependency_groups);
    let semver = mem::take(&mut config.rcfile.semver_groups);
    let update = mem::take(&mut config.rcfile.update_groups);

    let version = match config.rcfile.get_version_groups(sources) {
      Ok(version) => Some(version),
      Err(err) => {
        errors.push(err);
        None
      }
    };

    if let Some(ref filters) = config.cli.filters
      && let Err(err) = filters.validate_dependency_types(&config.rcfile.all_dependency_types)
    {
      errors.push(err);
    }

    if !errors.is_empty() {
      return Err(ContextError::RcfileError(RcfileError::UnsupportedConfig(UnsupportedConfigErrors(
        errors,
      ))));
    }

    Ok(Self {
      dependency,
      semver,
      update,
      version: version.expect("version groups present when no errors"),
    })
  }
}

/// Validate every dep-type-filter selector (`dependency_groups`,
/// `semver_groups`, raw `version_groups`) against the post-discovery list of
/// dependency types.
pub(super) fn validate_post_discovery(rcfile: &Rcfile) -> Vec<UnsupportedConfigError> {
  let mut errors = Vec::new();
  for selector in &rcfile.dependency_groups {
    if let Err(err) = selector.validate_dependency_types(&rcfile.all_dependency_types) {
      errors.push(err);
    }
  }
  for group in &rcfile.semver_groups {
    if let Err(err) = group.selector.validate_dependency_types(&rcfile.all_dependency_types) {
      errors.push(err);
    }
  }
  for group in &rcfile.update_groups {
    if let Err(err) = group.selector.validate_dependency_types(&rcfile.all_dependency_types) {
      errors.push(err);
    }
  }
  for group in &rcfile.version_groups {
    if let Err(err) = validate_raw_dep_types(&group.dependency_types, &rcfile.all_dependency_types) {
      errors.push(err);
    }
  }
  errors
}
