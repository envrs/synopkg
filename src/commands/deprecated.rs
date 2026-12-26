//! The commands of v13 which v14 does not have. Each prints what replaced
//! it and how to migrate, and fails.

use {
  crate::{context::Context, errors::SynopkgError},
  colored::{ColoredString, Colorize},
};

/// What to tell someone who runs a command which v14 does not have.
pub struct Notice {
  /// The command, and what became of it.
  title: &'static str,
  /// Why it changed, as paragraphs of lines.
  explanation: &'static [fn() -> Vec<String>],
  /// The heading over the v13 and v14 commands.
  example_heading: &'static str,
  /// A way the command was run in v13.
  v13_command: &'static str,
  /// What to run in its place.
  v14_command: Replacement,
  /// Where the migration guide covers this command.
  url: &'static str,
}

/// What to run in v14 in place of a v13 command.
enum Replacement {
  Command(&'static str),
  NotYetImplemented,
}

pub const FIX_MISMATCHES: Notice = Notice {
  title: "fix-mismatches → fix",
  explanation: &[fix_commands_were_merged],
  example_heading: "Migration Example:",
  v13_command: "synopkg fix-mismatches",
  v14_command: Replacement::Command("synopkg fix"),
  url: "https://envrs.github.io/synopkg/guide/migrate-v14/#fix-mismatches--fix",
};

pub const LINT_SEMVER_RANGES: Notice = Notice {
  title: "lint-semver-ranges → lint",
  explanation: &[lint_commands_were_merged, ranges_and_versions_are_checked_together],
  example_heading: "Migration Example:",
  v13_command: "synopkg lint-semver-ranges",
  v14_command: Replacement::Command("synopkg lint"),
  url: "https://envrs.github.io/synopkg/guide/migrate-v14/#lint-semver-ranges--lint",
};

pub const LIST_MISMATCHES: Notice = Notice {
  title: "list-mismatches → lint",
  explanation: &[lint_commands_were_merged],
  example_heading: "Migration Example:",
  v13_command: "synopkg list-mismatches --types prod,dev",
  v14_command: Replacement::Command("synopkg lint --dependency-types prod,dev"),
  url: "https://envrs.github.io/synopkg/guide/migrate-v14/#list-mismatches--lint",
};

pub const PROMPT: Notice = Notice {
  title: "prompt → Removed",
  explanation: &[prompt_is_not_yet_available, what_prompt_was_for],
  example_heading: "Status:",
  v13_command: "synopkg prompt",
  v14_command: Replacement::NotYetImplemented,
  url: "https://envrs.github.io/synopkg/guide/migrate-v14/#prompt--removed",
};

pub const SET_SEMVER_RANGES: Notice = Notice {
  title: "set-semver-ranges → fix",
  explanation: &[fix_commands_were_merged, ranges_and_versions_are_checked_together],
  example_heading: "Migration Example:",
  v13_command: "synopkg set-semver-ranges",
  v14_command: Replacement::Command("synopkg fix"),
  url: "https://envrs.github.io/synopkg/guide/migrate-v14/#set-semver-ranges--fix",
};

/// Print the notice for a command which v14 does not have. Always an error:
/// the command did not do what was asked of it.
pub fn run(_ctx: Context, notice: &Notice) -> Result<Context, SynopkgError> {
  Err(show(notice))
}

/// Print the deprecation notice and return the command error.
pub fn show(notice: &Notice) -> SynopkgError {
  eprintln!("{}", "Deprecated in synopkg v14".red().bold());
  eprintln!();
  eprintln!("{}", notice.title.yellow().bold());
  eprintln!();
  for paragraph in notice.explanation {
    paragraph().iter().for_each(|line| eprintln!("{line}"));
    eprintln!();
  }
  eprintln!("{}", notice.example_heading.bold());
  eprintln!();
  eprintln!("  {}", "# v13".dimmed());
  eprintln!("  {}", notice.v13_command.dimmed());
  eprintln!();
  eprintln!("  {}", "# v14".dimmed());
  eprintln!("  {}", notice.v14_command.coloured());
  eprintln!();
  eprintln!("{}", notice.url.blue().underline());
  eprintln!();
  SynopkgError::DeprecatedCommand
}

/// The deprecation notice for a removed command, if any.
pub fn notice_for(subcommand: crate::cli::Subcommand) -> Option<&'static Notice> {
  match subcommand {
    crate::cli::Subcommand::FixMismatches => Some(&FIX_MISMATCHES),
    crate::cli::Subcommand::LintSemverRanges => Some(&LINT_SEMVER_RANGES),
    crate::cli::Subcommand::ListMismatches => Some(&LIST_MISMATCHES),
    crate::cli::Subcommand::Prompt => Some(&PROMPT),
    crate::cli::Subcommand::SetSemverRanges => Some(&SET_SEMVER_RANGES),
    _ => None,
  }
}

impl Replacement {
  fn coloured(&self) -> ColoredString {
    match self {
      Self::Command(command) => command.cyan(),
      Self::NotYetImplemented => "# Not yet implemented".red(),
    }
  }
}

fn fix_commands_were_merged() -> Vec<String> {
  vec![
    format!(
      "{} and {} have been merged into a single {} command which autofixes",
      "fix-mismatches".cyan(),
      "set-semver-ranges".cyan(),
      "fix".green()
    ),
    format!(
      "issues found by {}. The {} command no longer fixes formatting, which is now handled",
      "synopkg lint".green(),
      "fix".green()
    ),
    format!("by {}.", "synopkg format".green()),
  ]
}

fn lint_commands_were_merged() -> Vec<String> {
  vec![
    format!(
      "{} and {} have been merged into a single {} command which checks",
      "list-mismatches".cyan(),
      "lint-semver-ranges".cyan(),
      "lint".green()
    ),
    "whether every specifier matches the semver group and version group they belong to.".to_string(),
    format!(
      "The {} command no longer checks formatting, which is now handled by {}.",
      "lint".green(),
      "synopkg format --check".green()
    ),
  ]
}

fn ranges_and_versions_are_checked_together() -> Vec<String> {
  vec![
    "It's no longer possible to manage semver ranges without also checking version mismatches,".to_string(),
    "because the two things are so closely linked. Changes to semver ranges affect which".to_string(),
    "versions are considered valid and can indirectly cause version mismatches, so they are".to_string(),
    format!(
      "now always checked and changed together via the {} and {} commands.",
      "lint".green(),
      "fix".green()
    ),
  ]
}

fn prompt_is_not_yet_available() -> Vec<String> {
  vec![
    format!(
      "The {} command is an interactive prompt which lists all current issues which synopkg",
      "prompt".cyan()
    ),
    "can't fix automatically. It is not yet available in v14 and will be added at a later date.".to_string(),
  ]
}

fn what_prompt_was_for() -> Vec<String> {
  vec![
    "Synopkg can't automatically fix mismatches between specifiers it does not support,".to_string(),
    "which are usually specifiers which are not semver, such as pnpm overrides, or complex".to_string(),
    format!("semver specifiers like {}.", "^1.2.3 || ^2.0.0".cyan()),
  ]
}
