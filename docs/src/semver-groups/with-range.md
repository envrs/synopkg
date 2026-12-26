Ensure all dependencies within this group have the specified semver range.

## Configuration

### range `Required`

Which semver range every dependency in this group should use.

| Value  | Example   |
| ------ | --------- |
| `""`   | `1.2.3`   |
| `"^"`  | `^1.2.3`  |
| `"~"`  | `~1.2.3`  |
| `">="` | `>=1.2.3` |
| `">"`  | `>1.2.3`  |
| `"<="` | `<=1.2.3` |
| `"<"`  | `<1.2.3`  |
| `"*"`  | `*`       |

```json title=".synopkgrc.json"
{
  "semverGroups": [
    {
      "dependencies": ["@foo/**"],
      "range": "~"
    }
  ]
}
```

### dependencies

### dependencyTypes

### specifierTypes

### label

### packages
