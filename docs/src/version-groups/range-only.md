Loosens synopkg to only enforce that every dependency uses the [semver range](`semver-range`) prefix required by its [semver group](`semver-group`) — `^`, `~`, exact, etc. and ignores the version number. This is useful when you want to standardise how packages pin their dependencies, but are otherwise not ready or don't want to enforce a specific version they all should use.

> **Note:**
This is not [`sameRange`](VERSION_GROUP_SAME_RANGE). `sameRange` checks that every range _overlaps_ on at least one shared version. `semverRangeOnly` only checks the prefix.

When the [`update`](../command/update.md) command runs, the new version is taken from the registry and the prefix from the semver group is applied to it.

## Examples

In this example we are only ensuring that semver ranges are used consistently. `dependencies` should use exact versions and `devDependencies` should use `~`, the specific versions are left unchanged.

```json title=".synopkgrc.json"
{
  "semverGroups": [
    {
      "label": "Use exact versions for dependencies",
      "dependencyTypes": ["prod"],
      "range": ""
    },
    {
      "label": "Use ~ for devDependencies",
      "dependencyTypes": ["dev"],
      "range": "~"
    }
  ],
  "versionGroups": [
    {
      "label": "Only enforce semver ranges, leave versions unchanged",
      "policy": "semverRangeOnly"
    }
  ]
}
```

## Configuration

### policy `Required`

Choose the `"semverRangeOnly"` policy to apply this behaviour to a Version Group.

```json title=".synopkgrc.json"
{
  "versionGroups": [
    {
      "dependencies": ["react"],
      "policy": "semverRangeOnly"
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
      "dependencies": ["react"],
      "policy": "semverRangeOnly",
      "severity": {
        "SemverRangeMismatch": "warn"
      }
    }
  ]
}
```

## Status Codes

These are all the issues that a {frontmatter.title} Version Group can find:

### Valid

- [MatchesSemverGroup](STATUS_MATCHES_SEMVER_GROUP)
- [IsLocalAndValid](STATUS_IS_LOCAL_AND_VALID)
- [IsIgnored](STATUS_IS_IGNORED)
- [IsScopedOverride](STATUS_IS_SCOPED_OVERRIDE)
- [IsOverrideRemoval](STATUS_IS_OVERRIDE_REMOVAL)
- [IsOverrideReference](STATUS_IS_OVERRIDE_REFERENCE)

### Fixable

- [SemverRangeMismatch](STATUS_SEMVER_RANGE_MISMATCH)
- [DiffersToNpmRegistry](STATUS_DIFFERS_TO_NPM_REGISTRY)
