## When this happens

- ✓ Instance is an override in `pnpm-workspace.yaml`, in `pnpm.overrides` read by a custom type, or in the `overrides` of an npm `package.json`
- ✓ Its value is `$` followed by a name, such as `$zoo`, meaning "use the version the root `package.json` declares for `zoo`"

A bare `$` is not a reference. Outside overrides, in `dependencies` or `resolutions` for example, `$zoo` is treated as any other version.

## Why it is valid

The version of `$zoo` is resolved by the package manager, so there is nothing for synopkg to compare with its siblings'. It does not decide the version they should use either, and `synopkg fix` leaves it as it is. synopkg does not check that `zoo` exists in the root `package.json`.

Banned, ignored and pinned [version groups](../version-groups.md) still apply: a pinned group overwrites the value, a banned group removes the instance and an ignored group ignores it. [Semver groups](../semver-groups.md) do not change it.
