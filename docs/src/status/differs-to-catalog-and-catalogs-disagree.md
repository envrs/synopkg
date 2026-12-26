## When this happens

- ✓ Instance is in a [Highest Semver](VERSION_GROUP_HIGHEST_SEMVER) or [Lowest Semver](VERSION_GROUP_LOWEST_SEMVER) version group
- ✓ The `catalog:` instances in the group reference two or more different catalogs
- ✘ Instance does not use the `catalog:` protocol
- ? Synopkg cannot determine which catalog the instance should use

Each `catalog:` instance is reported as [IsCatalog](STATUS_IS_CATALOG) or [DependsOnMissingCatalogDefinition](STATUS_DEPENDS_ON_MISSING_CATALOG_DEFINITION) on its own merits. In pnpm and Bun `catalog:` and `catalog:default` are the same catalog; in Yarn they are different catalogs.

## Severity
