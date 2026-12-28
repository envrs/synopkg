## When this happens

- ✓ Instance is in a [Highest Semver](VERSION_GROUP_HIGHEST_SEMVER) or [Lowest Semver](VERSION_GROUP_LOWEST_SEMVER) version group
- ✓ Instance has same [Semver Number](REF_GLOSSARY#semver-number) as highest/lowest semver in its group
- ✘ Instance mismatches its [With Range](SEMVER_GROUP_WITH_RANGE) semver group
- ✓ Range preferred by semver group satisfies the highest/lowest semver
- ✓ Fixing the semver range satisfy both groups

## Severity

Configurable via [`severity`](REF_SEVERITY) on any of the following version groups: [Highest Semver](VERSION_GROUP_HIGHEST_SEMVER), [Lowest Semver](VERSION_GROUP_LOWEST_SEMVER), [Same Range](VERSION_GROUP_SAME_RANGE), [Same Minor](VERSION_GROUP_SAME_MINOR), [Range Only](VERSION_GROUP_RANGE_ONLY), [Snapped To](VERSION_GROUP_SNAPPED_TO).
