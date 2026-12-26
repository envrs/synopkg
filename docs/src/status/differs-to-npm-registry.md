## When this happens

- ✓ Instance is in a [Highest Semver](VERSION_GROUP_HIGHEST_SEMVER), [Lowest Semver](VERSION_GROUP_LOWEST_SEMVER), or [Range Only](VERSION_GROUP_RANGE_ONLY) version group, or is a [catalog definition](REF_GLOSSARY#catalog-definition)
- ✘ Instance is older than highest semver published to its [registry](../command/update.md#registries)

## Severity

Not configurable via [`severity`](REF_SEVERITY). Registry-update behaviour is controlled by [`updateGroups`](../update-groups.md). Writing `DiffersToNpmRegistry` in a `severity` map fails with `InvalidSeverityKey`.

Only the [`update`](../command/update.md) command surfaces this status; [`fix`](../command/fix.md), [`lint`](../command/lint.md), and [`list`](../command/list.md) are unaffected by it.
