Synchronise versions by following a source package. Every dependency in this group will use the same version as defined in the packages you've designated via the `snapTo` array.

This is useful when certain packages within your monorepo are the source of truth for dependency versions. For example, if your main application package has been carefully tested with specific versions, you want all other packages to follow those same versions to ensure consistency and reduce the variables in your system.

## Configuration

### snapTo `Required`

- The values refer to the `name` property of the package.json files developed in your monorepo.
- Multiple values can be added to provide fallback packages to try in the event that the dependency is not present in the earlier packages in the array.

```json title="Ensure all packages use whatever version of react that mobile-app is using"
{
  "versionGroups": [
    {
      "dependencies": ["react", "react-native"],
      "snapTo": ["mobile-app"]
    }
  ]
}
```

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
      "dependencies": ["react", "react-native"],
      "snapTo": ["mobile-app"],
      "severity": {
        "DiffersToSnapTarget": "error",
        "RefuseToSnapLocal": "fix"
      }
    }
  ]
}
```

## Status Codes

These are all the issues that a {frontmatter.title} Version Group can find:

### Valid

- [IsIdenticalToSnapTarget](STATUS_IS_IDENTICAL_TO_SNAP_TARGET)
- [SatisfiesSnapTarget](STATUS_SATISFIES_SNAP_TARGET)
- [IsScopedOverride](STATUS_IS_SCOPED_OVERRIDE)
- [IsOverrideRemoval](STATUS_IS_OVERRIDE_REMOVAL)
- [IsOverrideReference](STATUS_IS_OVERRIDE_REFERENCE)

### Fixable

- [DiffersToSnapTarget](STATUS_DIFFERS_TO_SNAP_TARGET)
- [SemverRangeMismatch](STATUS_SEMVER_RANGE_MISMATCH)

### Suspect

- [RefuseToSnapLocal](STATUS_REFUSE_TO_SNAP_LOCAL)
- [DependsOnMissingSnapTarget](STATUS_DEPENDS_ON_MISSING_SNAP_TARGET)

### Conflict

- [MatchConflictsWithSnapTarget](STATUS_MATCH_CONFLICTS_WITH_SNAP_TARGET)
- [MismatchConflictsWithSnapTarget](STATUS_MISMATCH_CONFLICTS_WITH_SNAP_TARGET)
