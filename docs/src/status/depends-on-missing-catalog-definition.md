## When this happens

- ✓ Instance uses the `catalog:` protocol (bare `catalog:` or `catalog:{name}`)
- ✓ Instance is in a [Catalog](VERSION_GROUP_CATALOG), [Highest Semver](VERSION_GROUP_HIGHEST_SEMVER) or [Lowest Semver](VERSION_GROUP_LOWEST_SEMVER) version group
- ✘ The referenced catalog does not exist OR the dependency name is not defined in it

In Yarn, `catalog:default` refers to `catalogs.default`, not the top-level `catalog`. See [Catalog Names](REF_DEPENDENCY_TYPES#catalog-names).

## Severity
