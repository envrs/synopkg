## When this happens

- ✓ Instance is in a [Highest Semver](VERSION_GROUP_HIGHEST_SEMVER) or [Lowest Semver](VERSION_GROUP_LOWEST_SEMVER) version group
- ✓ One or more other instances use the `catalog:` protocol
- ✓ Every `catalog:` instance references the same catalog
- ✓ That catalog defines the dependency
- ✘ Instance does not use the `catalog:` protocol
- ! `catalog:` protocol wins

If every `catalog:` instance writes the reference the same way, such as `catalog:default`, the fix uses that form. Otherwise it uses `catalog:` or `catalog:{name}`. When the `catalog:` instances reference different catalogs, the result is [DiffersToCatalogAndCatalogsDisagree](STATUS_DIFFERS_TO_CATALOG_AND_CATALOGS_DISAGREE). When the catalog does not define the dependency, see [MissingFromCatalog](STATUS_MISSING_FROM_CATALOG).

## Severity

Configurable via [`severity`](REF_SEVERITY) on a [Highest Semver](VERSION_GROUP_HIGHEST_SEMVER) or [Lowest Semver](VERSION_GROUP_LOWEST_SEMVER) version group.
