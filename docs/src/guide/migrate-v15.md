```bash
npm install --save-dev synopkg
```

## `pnpmOverrides` now reads `pnpm-workspace.yaml`

The default `pnpmOverrides` dependency type now reads [`overrides`](https://pnpm.io/settings#overrides) from `pnpm-workspace.yaml` instead of `pnpm.overrides` in `package.json`. This matches pnpm's current convention for managing overrides: pnpm 11 and later ignore `pnpm.overrides` in `package.json`.

### Restoring the legacy behaviour

If your overrides still live in `package.json` under `pnpm.overrides`, define `pnpmOverridesLegacy` in your config to point at the legacy location:

```json title=".synopkgrc.json"
{
  "customTypes": {
    "pnpmOverridesLegacy": {
      "strategy": "versionsByName",
      "path": "pnpm.overrides"
    }
  }
}
```

The default `pnpmOverrides` continues to manage the YAML location.

Keys in `pnpmOverridesLegacy` are read as [pnpm override keys](REF_DEPENDENCY_TYPES#pnpm-override-keys), the same as in `pnpmOverrides`: `qar@1>zoo` and `zoo@<2` are read as the dependency `zoo`. This applies to a custom type whose `path` is `pnpm.overrides`, whatever its name.
