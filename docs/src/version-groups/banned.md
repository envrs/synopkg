Prevent dependencies from being used anywhere in your monorepo, or only in specific packages. Common cases are blocking legacy packages, conflicting libraries, or packages that violate your security or licensing policy. When synopkg finds a banned dependency, it flags it as an issue that must be removed. `fix` deletes it from package.json files (including npm `overrides`, where parent objects left empty are removed too) and from `pnpm-workspace.yaml` catalogs and `overrides`. A [scoped override](`scoped-override`) such as `qar@1>zoo` is banned only when `dependencies` matches its key, such as `"qar@1>zoo"` or `"**>zoo"`, so `"zoo"` alone leaves it in place.

## Configuration

### isBanned `Required`

This property activates this behaviour for a given Version Group.

```json title=".synopkgrc.json"
{
  "versionGroups": [
    {
      "dependencies": ["never-gonna"],
      "isBanned": true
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
      "dependencies": ["never-gonna"],
      "isBanned": true,
      "severity": {
        "IsBanned": "error"
      }
    }
  ]
}
```

## Status Codes

These are all the issues that a {frontmatter.title} Version Group can find:

### Fixable

- [IsBanned](STATUS_IS_BANNED)

### Suspect

- [RefuseToBanLocal](STATUS_REFUSE_TO_BAN_LOCAL)
