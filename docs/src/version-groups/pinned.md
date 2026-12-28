Pin the version of all dependencies in this group to match a specific version you've defined.

## Configuration

### pinVersion `Required`

The version specifier you would like to use, this can be anything supported by a package manager.

```json title=".synopkgrc.json"
{
  "versionGroups": [
    {
      "dependencies": ["@types/node"],
      "pinVersion": "18.14.2"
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
      "dependencies": ["@types/node"],
      "pinVersion": "18.14.2",
      "severity": {
        "DiffersToPin": "error",
        "RefuseToPinLocal": "fix"
      }
    }
  ]
}
```

## Status Codes

These are all the issues that a {frontmatter.title} Version Group can find:

### Valid

- [IsIdenticalToPin](STATUS_IS_IDENTICAL_TO_PIN)

### Fixable

- [DiffersToPin](STATUS_DIFFERS_TO_PIN)
- [PinOverridesSemverRange](STATUS_PIN_OVERRIDES_SEMVER_RANGE)
- [PinOverridesSemverRangeMismatch](STATUS_PIN_OVERRIDES_SEMVER_RANGE_MISMATCH)

### Suspect

- [RefuseToPinLocal](STATUS_REFUSE_TO_PIN_LOCAL)
