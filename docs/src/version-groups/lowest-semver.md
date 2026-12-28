Require all dependencies in this group to use the lowest semver version found of all the instances where it is already installed in your monorepo. When versions differ, synopkg will align them to the lowest one installed.

## Examples

```json title="Choose the lowest valid semver version when fixing mismatches"
{
  "versionGroups": [
    {
      "dependencies": ["swing", "low"],
      "preferVersion": "lowestSemver"
    }
  ]
}
```

## Configuration

### preferVersion `Required`

Must be set to `lowestSemver`.

### dependencies `Optional`

### dependencyTypes `Optional`

### specifierTypes `Optional`

### label `Optional`

### packages `Optional`

### severity `Optional`

```json title=".synopkgrc.json"
{
  "versionGroups": [
    {
      "dependencies": ["swing", "low"],
      "preferVersion": "lowestSemver",
      "severity": {
        "DiffersToHighestOrLowestSemver": "warn"
      }
    }
  ]
}
```

`DiffersToNpmRegistry` is **not** configurable via `severity`. Registry-update behaviour is controlled by [`updateGroups`](../update-groups.md).

## The `catalog:` protocol

When no locally developed package decides first and any instance uses `catalog:`, the `catalog:` protocol wins over semver. Each `catalog:` instance's catalog is resolved first: pnpm and Bun treat `catalog:` and `catalog:default` as the same catalog, Yarn treats them as different ones.

- Every `catalog:` instance references one catalog which defines the dependency: the other instances are [DiffersToCatalog](STATUS_DIFFERS_TO_CATALOG) and `fix` rewrites them to use it.
- That catalog does not define the dependency: the `catalog:` instances are [DependsOnMissingCatalogDefinition](STATUS_DEPENDS_ON_MISSING_CATALOG_DEFINITION) and the others are [MissingFromCatalog](STATUS_MISSING_FROM_CATALOG), which `fix` resolves by adding the lowest version to the catalog.
- The `catalog:` instances reference different catalogs: the others are [DiffersToCatalogAndCatalogsDisagree](STATUS_DIFFERS_TO_CATALOG_AND_CATALOGS_DISAGREE).

## Status Codes

These are all the issues that a {frontmatter.title} Version Group can find:

### Valid

- [IsHighestOrLowestSemver](STATUS_IS_HIGHEST_OR_LOWEST_SEMVER)
- [SatisfiesHighestOrLowestSemver](STATUS_SATISFIES_HIGHEST_OR_LOWEST_SEMVER)
- [IsIdenticalToLocal](STATUS_IS_IDENTICAL_TO_LOCAL)
- [SatisfiesLocal](STATUS_SATISFIES_LOCAL)
- [IsLocalAndValid](STATUS_IS_LOCAL_AND_VALID)
- [IsNonSemverButIdentical](STATUS_IS_NON_SEMVER_BUT_IDENTICAL)
- [IsCatalog](STATUS_IS_CATALOG)
- [IsCatalogDefinition](STATUS_IS_CATALOG_DEFINITION)
- [IsIgnored](STATUS_IS_IGNORED)
- [IsScopedOverride](STATUS_IS_SCOPED_OVERRIDE)
- [IsOverrideRemoval](STATUS_IS_OVERRIDE_REMOVAL)
- [IsOverrideReference](STATUS_IS_OVERRIDE_REFERENCE)

### Fixable

- [DiffersToHighestOrLowestSemver](STATUS_DIFFERS_TO_HIGHEST_OR_LOWEST_SEMVER)
- [DiffersToLocal](STATUS_DIFFERS_TO_LOCAL)
- [DiffersToCatalog](STATUS_DIFFERS_TO_CATALOG)
- [MissingFromCatalog](STATUS_MISSING_FROM_CATALOG)
- [DiffersToNpmRegistry](STATUS_DIFFERS_TO_NPM_REGISTRY)
- [SemverRangeMismatch](STATUS_SEMVER_RANGE_MISMATCH)

### Unfixable

- [DependsOnInvalidLocalPackage](STATUS_DEPENDS_ON_INVALID_LOCAL_PACKAGE)
- [NonSemverMismatch](STATUS_NON_SEMVER_MISMATCH)
- [DiffersToCatalogAndCatalogsDisagree](STATUS_DIFFERS_TO_CATALOG_AND_CATALOGS_DISAGREE)
- [MissingFromCatalogAndNonSemverMismatch](STATUS_MISSING_FROM_CATALOG_AND_NON_SEMVER_MISMATCH)
- [CannotInferCatalogFile](STATUS_CANNOT_INFER_CATALOG_FILE)

### Suspect

- [InvalidLocalVersion](STATUS_INVALID_LOCAL_VERSION)
- [DependsOnMissingCatalogDefinition](STATUS_DEPENDS_ON_MISSING_CATALOG_DEFINITION)

### Conflict

- [MatchConflictsWithHighestOrLowestSemver](STATUS_MATCH_CONFLICTS_WITH_HIGHEST_OR_LOWEST_SEMVER)
- [MismatchConflictsWithHighestOrLowestSemver](STATUS_MISMATCH_CONFLICTS_WITH_HIGHEST_OR_LOWEST_SEMVER)
- [MatchConflictsWithLocal](STATUS_MATCH_CONFLICTS_WITH_LOCAL)
- [MismatchConflictsWithLocal](STATUS_MISMATCH_CONFLICTS_WITH_LOCAL)
