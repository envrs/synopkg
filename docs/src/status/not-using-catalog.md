## When this happens

- ✓ Instance is in a [Catalog](VERSION_GROUP_CATALOG) version group
- ✓ Instance's dependency is defined in exactly one catalog
- ✘ Instance does not use the `catalog:` protocol
- ! Fix: replace specifier with `catalog:` or `catalog:{name}`

## Severity

Configurable via [`severity`](REF_SEVERITY) on a [Catalog](VERSION_GROUP_CATALOG) version group.
