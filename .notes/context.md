# Synopkg Architecture

Rust CLI for synchronising npm dependency versions across JavaScript monorepos.

## Mental model

```
CLI args -> load env/config/registry config -> discover sources/files
        -> build Context (instances + version/semver/update groups)
        -> inspect (assign InstanceState / formatting issues)
        -> command reports/fixes/writes -> exit code
```

Each dependency occurrence is an **Instance** with a state describing whether it follows configured rules.

## Pipeline (current)

1. **Parse/prepare** — `src/cli.rs` parses args; `src/main.rs` selects runtime/client.
2. **Build context** — `src/synopkg.rs` loads config (`rcfile`), registry config, source patterns, and builds `Context` (`src/context/*`).
3. **Inspect** — `src/visit_packages.rs` assigns version/semver states; `src/visit_formatting.rs` checks package.json formatting/value rules.
4. **Run command** — `src/commands/*` renders reports, applies fixes/updates, and writes through `Disk`.

## Key types / entry points

| Purpose | Location |
| --- | --- |
| Process entry / dispatch | `src/main.rs`, `src/synopkg.rs` |
| CLI definition/parsing | `src/cli.rs`, `src/cli/definition.rs`, `src/cli/subcommand.rs` |
| Central project state | `src/context.rs`, `src/context/*.rs` |
| Config loading/validation | `src/rcfile.rs`, `src/rcfile/from_disk.rs`, `src/rcfile/*` |
| Source discovery / file IO | `src/source_patterns.rs`, `src/sources*.rs`, `src/disk.rs`, `src/disk/*` |
| Instance model/state | `src/instance.rs`, `src/instance/*.rs`, `src/instance_state` (see `instance` module) |
| Version policy logic | `src/version_group.rs`, `src/version_group/*.rs` |
| Formatting/value-group logic | `src/visit_formatting.rs`, `src/visit_formatting/*.rs` |
| Registry/update | `src/registry/*`, `src/commands/update/*` |
| Commands | `src/commands/*.rs` |

## How to inspect variants/behavior

Prefer code search over static lists (variants evolve):

```bash
rg "pub enum ValidInstance|pub enum FixableInstance|pub enum UnfixableInstance|pub enum SuspectInstance" src/instance
rg "pub enum VersionGroup" src/version_group.rs
rg "pub fn run" src/commands
```

## Tests

- Unit tests are colocated as `*_test.rs` / `#[cfg(test)]` modules near implementation.
- Integration/CLI tests live under `tests/`.
- Fixtures live under `fixtures/`.

## Working notes

- Prefer small, evidence-based fixes; preserve CLI/config contracts unless a task requires change.
- For config/registry behavior, check `src/rcfile/*` and `src/registry/config/*` together.
- For update behavior, check `src/commands/update/*`, `src/registry/updates.rs`, and `src/version_group/registry_updates.rs`.
