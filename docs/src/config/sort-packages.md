When using the `format` command, enables sorting the root properties of `package.json` in alphabetical order.

This pairs well with the [`sortFirst`](../config/sort-first.md) option, allowing you to ensure that eg. the `name` and `version` properties are always at the top of the file, with the other properties following in A-Z order.

## Default Value

```json title=".synopkgrc.json"
{
  "sortPackages": true
}
```

> **Note:**
There is no equivalent CLI Option for this configuration.

