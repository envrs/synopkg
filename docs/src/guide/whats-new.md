## `update` inherits release age settings from your package manager `16.0.0`

[`minimumReleaseAge`](../config/minimum-release-age.md) is now read from `.npmrc`, `pnpm-workspace.yaml`, `.yarnrc.yml` or `bunfig.toml` when the rcfile does not set it, and the new [`minimumReleaseAgeExclude`](../config/minimum-release-age.md_EXCLUDE) exempts packages from it, also inherited from your package manager. Before, only `pnpm-workspace.yaml` was read, and not the exclude list. An invalid value fails `update` with `Invalid <key> in <source>`.

## Override keys are read as the dependency they override `16.0.0`

Synopkg reads the key of a pnpm override, an npm override or a Yarn resolution as the dependency it overrides, so `qar@1>zoo`, `zoo@<2`, `zoo:prod` and `qar/zoo` are all instances of `zoo`. An override which replaces `zoo` everywhere joins the version group of `zoo` and is compared and fixed like any other instance. An override which replaces `zoo` only for some of its dependents is a [scoped override](`scoped-override`), reported as [IsScopedOverride](STATUS_IS_SCOPED_OVERRIDE): valid, left out of version mismatch checks, and never deciding the version its siblings should use.

A scoped override is only selected by a [`dependencies`](../config/dependency-groups.md#dependencies) pattern that matches its [key](../reference/glossary.md), such as `qar@1>zoo` or `**>zoo`. Otherwise synopkg reports it as IsScopedOverride and leaves it unchanged. Version, semver, update and dependency groups, and `--dependencies`, all follow this rule. Any other instance is matched by its name or its key.

- **pnpm:** keys in `pnpmOverrides`, and in a custom type which reads `pnpm.overrides` from `package.json`, are read as [pnpm override keys](REF_DEPENDENCY_TYPES#pnpm-override-keys). A key with a parent or a range, such as `qar@1>zoo`, `zoo@<2` or `zoo@`, or with a `:prod`, `:optional` or `:peer` suffix, is scoped.
- **npm:** [`overrides`](REF_DEPENDENCY_TYPES#npm-override-keys) are read at any depth. `"qar@1": { "zoo": "2.0.0" }` is the dependency `zoo` with the key `qar@1>zoo`, and the `"."` value of `"foo": { ".": "1.0.0" }` is `foo`. Anything nested, and any key with a range such as `zoo@^1`, is scoped. `zoo@` and `zoo@*` apply to every `zoo`, so they are not. `fix` writes nested values in place, and a banned group removes only that entry and any parent object it leaves empty.
- **Yarn:** in a Yarn project, [`resolutions`](REF_DEPENDENCY_TYPES#resolution-keys) are read the same way. `zoo` and `@s/zoo` are not scoped, nor is `**/zoo` in Yarn 1. A key with one parent or a range, such as `qar/zoo`, `qar@1/zoo` or `zoo@^1`, is scoped, and in Yarn 1 so is a deeper path such as `qar/**/zoo`. Yarn 2+ ignores a key which starts with `**/` or `*/`, or has more than one parent, so in a Yarn 2+ project synopkg keeps it as written. A project is Yarn 2+ when it has a `.yarnrc.yml`, `packageManager` names `yarn@2` or later, or `yarn.lock` starts with `__metadata:`. In any other project, keys in `resolutions` are kept as written, because npm and pnpm 11 don't read them.

In pnpm overrides, a value of `"-"` ([IsOverrideRemoval](STATUS_IS_OVERRIDE_REMOVAL)) or `$zoo` ([IsOverrideReference](STATUS_IS_OVERRIDE_REFERENCE)) is valid and left out of version mismatch checks, and [`fix`](../command/fix.md) does not overwrite it. `$zoo` is recognised in npm `overrides` too.

The key is shown in `lint` and `list` output when it differs from the name, and in a new `key` field in [`json`](../command/json.md) output. Writing a `pnpm-workspace.yaml` entry whose key contains `:`, such as `zoo:prod`, no longer fails or rewrites the key, and the spacing and trailing comment of an edited value are kept.

### Behaviour changes from 15.5.0

- An override key is no longer its own dependency. The pnpm override `qar@1>zoo`, the npm override `zoo@^1` and the Yarn resolution `qar/zoo` were dependencies with those names; they are now scoped overrides of `zoo`. Nested npm overrides were ignored; they are now read.
- The Yarn 1 resolution `**/zoo`, and the npm overrides `zoo@` and `zoo@*`, now join the version group of `zoo`, so a mismatch with `zoo` is reported and fixed.
- In [`json`](../command/json.md) output, `dependency` and `dependencyGroup` hold the dependency name, `zoo`, and the key is in `key`. Before, `dependency` was `qar@1>zoo`.
- Three statuses are new, all valid: [IsScopedOverride](STATUS_IS_SCOPED_OVERRIDE), [IsOverrideRemoval](STATUS_IS_OVERRIDE_REMOVAL) and [IsOverrideReference](STATUS_IS_OVERRIDE_REFERENCE). `"-"` and `$zoo` were compared as versions, so `fix` could overwrite them.
- A group with no `dependencies` no longer selects a scoped override, so a catch-all semver group no longer applies its range to one, and plain [`update`](../command/update.md#scoped-overrides) no longer offers it updates. Use a pattern that matches its key, such as `**>zoo`.
- `packageManager` decides which package manager a project uses before its lock files do, as described in the next section.
- A `dependencies` or `packages` pattern which starts with `**/`, such as `**/zoo`, no longer matches `kazoo`.

## Packages are found where your package manager finds them `16.0.0`

Synopkg finds a project's packages in the file its package manager reads: `packages` in `pnpm-workspace.yaml` for pnpm, and `workspaces` in `package.json` for npm, Yarn and Bun. Before, `workspaces` was read first, so a pnpm project which still had a `workspaces` field, which pnpm ignores, was read from the wrong list. See [`source`](../config/source.md).

Synopkg also reads `packageManager` in the root `package.json`, such as `"pnpm@9.1.0"`, before looking for lock files. A project whose `packageManager` names a different tool from its lock file now follows `packageManager` when finding packages, for [catalogs](VERSION_GROUP_CATALOG) and for the registries [`update`](../command/update.md#registries) asks.

## `**/` patterns match whole names `16.0.0`

A `dependencies` or `packages` pattern in any group, or in `--dependencies` and `--packages`, which starts with `**/`, such as `**/zoo`, now matches `zoo`, `@scope/zoo` and `qar/zoo` but no longer `kazoo`. Before, it matched any name ending in `zoo`.
## `catalog:` is checked in Highest Semver and Lowest Semver groups

When any instance of a dependency uses `catalog:` and no locally developed package decides first, a [Highest Semver](VERSION_GROUP_HIGHEST_SEMVER) or [Lowest Semver](VERSION_GROUP_LOWEST_SEMVER) group now checks that every `catalog:` instance references the same catalog and that the catalog defines the dependency. pnpm and Bun treat `catalog:` and `catalog:default` as the same catalog; Yarn treats them as different ones.

- A `catalog:` reference to a definition which does not exist is now reported as [DependsOnMissingCatalogDefinition](STATUS_DEPENDS_ON_MISSING_CATALOG_DEFINITION). Before, it passed silently in these groups.
- The other instances are then [MissingFromCatalog](STATUS_MISSING_FROM_CATALOG), and [`fix`](../command/fix.md) adds the dependency to the catalog with the highest version, or the lowest in a Lowest Semver group, then rewrites them. When the versions cannot be merged, or the package manager cannot create catalogs, they are [MissingFromCatalogAndNonSemverMismatch](STATUS_MISSING_FROM_CATALOG_AND_NON_SEMVER_MISMATCH) or [CannotInferCatalogFile](STATUS_CANNOT_INFER_CATALOG_FILE).
- When the `catalog:` instances reference different catalogs, the others are [DiffersToCatalogAndCatalogsDisagree](STATUS_DIFFERS_TO_CATALOG_AND_CATALOGS_DISAGREE), which `fix` does not change.
- [`severity`](REF_SEVERITY) accepts `MissingFromCatalog` on these groups.

Whether a catalog defines a dependency is judged against every catalog in the project, even when `--dependency-types` or other filters leave the definitions out of the run. This applies to Catalog groups too.

## Yarn catalogs

Synopkg reads [Yarn catalogs](REF_DEPENDENCY_TYPES#catalog-names) (Yarn 4.10+) from the root `.yarnrc.yml`, as it does pnpm and Bun catalogs. Use `yarnCatalog` and `yarnCatalog:<name>` in `--dependency-types` and in group `dependencyTypes`. [`fix`](../command/fix.md) and [`update`](../command/update.md) edit the file and leave the rest of it byte-for-byte; `fix` adds a missing dependency only when the project is known to use Yarn 4.10.0 or later, otherwise it reports [CannotInferCatalogFile](STATUS_CANNOT_INFER_CATALOG_FILE). A `.yarnrc.yml` which cannot be parsed stops every command with an error naming the file, line and column.

In Yarn, `catalog:default` means `catalogs.default`, not the top-level `catalog`. In pnpm and Bun, `catalogs.default` is the default catalog, the same as `catalog`, and `fix` adds missing entries to whichever of the two exists. A file which defines both stops every command with an error, as pnpm rejects it.

Catalog fixes now pick the version to add more carefully:

- Instances already using `catalog:` are no longer counted when choosing the version to add to a catalog. Before, in a Catalog group they stopped the others being added, and those were reported as [MissingFromCatalogAndNonSemverMismatch](STATUS_MISSING_FROM_CATALOG_AND_NON_SEMVER_MISMATCH). Now they are [MissingFromCatalog](STATUS_MISSING_FROM_CATALOG) and `fix` adds the definition.
- The version is chosen per package. With a [`dependencyGroups`](../config/dependency-groups.md) alias over `react` and `react-dom`, each gets its own version. The alias still decides which catalog they use.

A Bun project with no root package.json now reports [CannotInferCatalogFile](STATUS_CANNOT_INFER_CATALOG_FILE). Catalog files are written before package.json files, so a catalog file which cannot be written leaves every package.json untouched. An empty `catalog:` key is filled in; any other non-mapping value is left alone and reported.

## Value groups keep any package.json value the same `15.5.0`

[`valueGroups`](../value-groups.md) give the packages they match values which are not versions, such as `author`, `license`, `repository` or `scripts`. [`format --check`](../command/format.md) reports a package which does not have them, as `PropertyDiffersFromValueGroup`, `PropertyIsBannedByValueGroup` or `PropertyIsNotInValueGroup`, with the value each property has and should have, and [`format`](../command/format.md) writes them. A value group's own [`severity`](../value-groups.md#severity) decides whether `PropertyIsNotInValueGroup` fails `format --check`. Every group which matches a package is applied in order, so broad defaults can be followed by more specific groups.

## A config file which cannot be loaded is an error `15.5.0`

A [config file](../config/synopkgrc.md) which is found but cannot be read, parsed or imported, or which fails validation, now exits 1 with a message such as `Could not load config from .synopkgrc.json:`. Before, synopkg ignored it and used the defaults.

## `formatBugs` keeps properties other than `url` `15.5.0`

[`formatBugs`](../config/format-bugs.md) now only shortens a `bugs` object whose sole property is `url`. Before, it replaced any `bugs` object which had a `url` with the URL alone, losing properties such as `email`.

## `update` uses the registries your package manager is configured to use `15.4.0`

[`update`](../command/update.md#registries) looks each package up on the registry your npm, Yarn, Bun or pnpm config names for it, and sends the credentials that config holds for it. It reads the same files and environment variables as your package manager: `.npmrc`, `.yarnrc.yml`, `bunfig.toml`, and for pnpm also `auth.ini`, `config.yaml` and `pnpm-workspace.yaml`. Before, every package came from `registry.npmjs.org`, or `npm.jsr.io` for `@jsr`, with no credentials.

A project `.npmrc` or `bunfig.toml`, and under Yarn Berry every `.yarnrc.yml` except `~/.yarnrc.yml`, is not trusted with your environment: `${VAR}` and a whole-value `$NAME` are not expanded in it, and a credential holding one is not sent, with a warning. A token from your environment cannot be sent to a host a project file names. Yarn Berry itself would send it, so a committed `npmAuthToken: "${NPM_TOKEN}"` in the project `.yarnrc.yml`, or CI which sets only `YARN_NPM_AUTH_TOKEN` against a committed `npmRegistryServer`, gets a `401` from `update`. Put the token under `npmRegistries` in `~/.yarnrc.yml`, or set `YARN_NPM_REGISTRY_SERVER` next to `YARN_NPM_AUTH_TOKEN`. See [Project files](../command/update.md#project-files).

A package whose registry cannot be resolved, such as a `registry` which is not a URL or holds an unset `${VAR}`, now fails instead of being looked up on the public registry. When a registry sends no publish times, `update` warns that [`minimumReleaseAge`](../config/minimum-release-age.md#registries-that-send-no-publish-times) is not enforced for its packages. A registry which answers `401` or `403` makes `update` exit 1, as described below.

## `update` lists failed registry requests `15.4.0`

[`update`](../command/update.md#failed-requests) lists each package it could not look up after the update table, with the status and host, such as `@a/ui: 401 from registry.example.com (auth from /repo/.npmrc)`. It exits 1, after applying the other updates, when a registry answers `401` or `403`, or when credentials were not sent because they would go over `http` to a registry which is not `localhost` or are not a valid header value. With `--check` that exit applies even when nothing is outdated, and `--check` also exits 1 when every lookup failed, so a registry which is down cannot pass a CI gate. Before, it printed `Failed to fetch <name>` with a warning that custom registries are not supported, and did not change the exit code.

## `formatRepository` shortens bare `github.com/` URLs `15.3.4`

[`formatRepository`](../config/format-repository.md) now shortens a `repository.url` which starts with `github.com/`, such as `github.com/foo/bar`, to `foo/bar`, as it already did for `https://github.com/foo/bar`.

## Invalid custom types are an error `15.3.4`

A [`customTypes`](../config/custom-types.md) entry with an unrecognised `strategy`, or with `strategy: "name~version"` and no `namePath`, now exits 1 with a message naming the entry, such as `customTypes.x.namePath is required when strategy is 'name~version'.`, instead of crashing.

## Complex ranges with prerelease versions `15.3.4`

Specifiers such as `>=1.0.0-rc.1 <2.0.0` are parsed as [`range-complex`](REF_SPECIFIER_TYPES) instead of being marked `unsupported`.

## `update` skips local packages and fully ignored dependencies `15.3.4`

[`update`](../command/update.md) no longer sends a dependency named like a package in your monorepo to the npm registry, nor one which an [ignored](../update-groups/ignored.md) update group matches in every instance. Before, a public package with the same name could have its version written into a [`semverRangeOnly`](VERSION_GROUP_RANGE_ONLY) group or a pnpm or bun catalog definition. See [`update`](../command/update.md) for the full rules.

## Registry cache moves to a per-user directory `15.3.4`

Responses are cached in `$XDG_CACHE_HOME/synopkg/cache.json`, else `<home>/.cache/synopkg/cache.json` where home is `$HOME`, else `$USERPROFILE`. With neither, nothing is cached on disk. Only [`update`](../command/update.md) reads or writes the cache, and it writes the file only when it fetched a response.

## Failed writes are listed and exit 1 `15.3.4`

When [`fix`](../command/fix.md), [`format`](../command/format.md) or [`update`](../command/update.md) cannot write a file, synopkg still writes the others, lists every file it failed to write with its path, such as `Failed to write /repo/packages/a/package.json: Permission denied (os error 13)`, and exits 1. Before, the first failure stopped the run and the files after it were not written.

## `fix` removes banned pnpm overrides `15.3.4`

[`fix`](../command/fix.md) now deletes a dependency matched by a [Banned](VERSION_GROUP_BANNED) version group from `overrides` in `pnpm-workspace.yaml`, as it already did for package.json files and catalogs. Before, the `IsBanned` status was reported as fixed but the override stayed in the file.

## Line endings are preserved `15.3.4`

Files synopkg rewrites keep their line endings on every line. A CRLF package.json or `pnpm-workspace.yaml` used to come out with a mix of LF and CRLF. A file which mixes them is rewritten with the most common ending, and LF wins a tie.

## Range Only version group `15.3.0`

[`semverRangeOnly`](VERSION_GROUP_RANGE_ONLY) enforces a consistent semver range prefix (`^`, `~`, exact) across instances without syncing the version numbers themselves.

## Update summary lists only accepted updates `15.3.0`

The summary printed after choosing updates to apply using [`synopkg update --interactive`](../command/update.md) now lists only the updates you actually applied, rather than every candidate found.

## Optionally override autofix per status code `15.2.0`

The [`severity`](REF_SEVERITY) map on a version group lets you disable autofixing on a per-[status code](../reference.md) basis, and instead error or warn.

```jsonc title=".synopkgrc.json"
{
  "versionGroups": [
    {
      "dependencies": ["lodash"],
      "isBanned": true,
      "severity": {
        "IsBanned": "warn",
      },
    },
  ],
}
```

## Extend source patterns instead of replacing `15.2.0`

A new [`sourceMode`](config/source.md_MODE) option (and `--source-mode` flag) can override the default of `"replace"` to use `"extend"` to append your package.json glob patterns to those discovered from `workspaces` / `pnpm-workspace.yaml` / `lerna.json`.

## Non-`package.json` files as sources `15.2.0`

A fairly niche feature request, but the [`source`](../config/source.md) option now accepts other `.json` filenames than `package.json` when explicitly listed. Some bugs with Glob and gitignore matching were also fixed in this release.

## Update Groups `15.1.1`

[`updateGroups`](../update-groups.md) control how and whether various parts of your monorepo should be updated from the npm registry. See [Targeted](../update-groups/targeted.md) and [Ignored](../update-groups/ignored.md).

```jsonc title=".synopkgrc.json"
{
  "updateGroups": [
    {
      "dependencies": ["storybook", "@storybook/**"],
      "target": "patch",
    },
    {
      "dependencyTypes": ["dev"],
      "target": "minor",
    },
    {
      "dependencyTypes": ["peer"],
      "isIgnored": true,
    },
  ],
}
```

When both the CLI's `--target` and a group's `target` apply, the **stricter** of the two wins.

## Interactive update picker `15.1.1`

`synopkg update --interactive` opens a keyboard-driven picker so you choose which updates to apply. Use `space` to toggle, `a` to toggle all, `enter` to confirm.

## Registry response caching `15.1.1`

Registry responses are cached on disk for 30 minutes by default to avoid repeat network calls. Pass `--no-cache` to bypass for the current run.

## pnpm and Bun catalogs `15.0.0`

Full support for the `catalog:` protocol. Define a dependency's version once and have every package consume it via `catalog:` or `catalog:{name}`.

- New [Catalog](VERSION_GROUP_CATALOG) version group enforces that matched dependencies live in a catalog and are consumed via the protocol.
- Synopkg writes catalog entries to `pnpm-workspace.yaml` (pnpm) or the root `package.json` (Bun), creating the implicit `default` catalog at fix time when one does not yet exist.
- Filter updates by catalog: `synopkg update --dependency-types pnpmCatalog`, or by named catalog: `pnpmCatalog:react18`.

## minimumReleaseAge `15.0.0`

[`minimumReleaseAge`](../config/minimum-release-age.md) excludes versions published more recently than the configured window, reducing supply-chain attack risk. Defaults to `1440` minutes (one day). Inherits from `pnpm-workspace.yaml` when unset; set `0` to disable.

## pnpmOverrides reads from pnpm-workspace.yaml `15.0.0`

**Breaking change.** The default `pnpmOverrides` dependency type now reads `overrides` from `pnpm-workspace.yaml` instead of `pnpm.overrides` in `package.json`. See the [v15 migration guide](GUIDE_MIGRATE_V15) for how to restore the legacy behaviour with `pnpmOverridesLegacy`.
