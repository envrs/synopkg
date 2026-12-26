Extend synopkg to manage other parts of package.json files than those provided by default.

Custom types behave identically to the default [dependency types](REF_DEPENDENCY_TYPES) (such as `prod` or `peer`). When you define a custom type, you are adding to the list of valid names that can be passed to the:

- `--dependency-types` CLI option
- `dependencyTypes` property of [Version Groups](../version-groups.md), [Semver Groups](../semver-groups.md), and [Dependency Groups](../config/dependency-groups.md).

This is how the default dependency types are defined:

```json title=".synopkgrc.json"
{
  "$schema": "./node_modules/synopkg/schema.json",
  "customTypes": {
    "dev": {
      "strategy": "versionsByName",
      "path": "devDependencies"
    },
    "local": {
      "strategy": "name~version",
      "namePath": "name",
      "path": "version"
    },
    "overrides": {
      "strategy": "versionsByName",
      "path": "overrides"
    },
    "peer": {
      "strategy": "versionsByName",
      "path": "peerDependencies"
    },
    "pnpmOverrides": {
      "strategy": "versionsByName",
      "path": "overrides",
      "source": "PnpmWorkspace"
    },
    "prod": {
      "strategy": "versionsByName",
      "path": "dependencies"
    },
    "resolutions": {
      "strategy": "versionsByName",
      "path": "resolutions"
    }
  }
}
```

Pick a strategy below based on the shape of your data. A `strategy` which is not one of the four below, or a `name~version` type without a `namePath`, is a configuration error and exits 1.

## `name@version`

A single string combining name and version, separated by `@`.

```json title="package.json"
{
  "packageManager": "pnpm@7.27.0"
}
```

```json title=".synopkgrc.json"
{
  "customTypes": {
    "packageManager": {
      "strategy": "name@version",
      "path": "packageManager"
    }
  }
}
```

### \[name\] `Required`

The name of the new dependency type you are adding to synopkg. Synopkg ships with built-in types like `prod`, `dev`, and `peer`; defining a custom type adds your chosen name to that list, ready to be referenced from:

1. `--dependency-types`
1. `versionGroup.dependencyTypes`
1. `semverGroup.dependencyTypes`
1. `dependencyGroup.dependencyTypes`

### \[name\].path `Required`

The location in each package.json of the `"name@version"` string. Use dot notation for nested properties (eg. `packageManager`, `some.nested.property`).

### \[name\].strategy `Required`

Must be `"name@version"`.

## `name~version`

The name and version live at two separate paths. Both must point directly to **string** values, not to a containing object.

```json title="package.json"
{
  "devEngines": {
    "runtime": {
      "name": "node",
      "version": "22.11.0"
    }
  }
}
```

```json title=".synopkgrc.json"
{
  "customTypes": {
    "devEnginesRuntime": {
      "strategy": "name~version",
      "namePath": "devEngines.runtime.name",
      "path": "devEngines.runtime.version"
    }
  }
}
```

A common mistake is pointing `path` at the containing object (`devEngines.runtime`) and `namePath` at `name` relative to it. Both paths are absolute from the package.json root and must resolve to strings.

### \[name\] `Required`

The name of the new dependency type you are adding to synopkg. Synopkg ships with built-in types like `prod`, `dev`, and `peer`; defining a custom type adds your chosen name to that list, ready to be referenced from:

1. `--dependency-types`
1. `versionGroup.dependencyTypes`
1. `semverGroup.dependencyTypes`
1. `dependencyGroup.dependencyTypes`

### \[name\].path `Required`

The location in each package.json of the version string. Absolute from the package.json root; must point to a string.

### \[name\].namePath `Required`

The location in each package.json of the dependency name. Absolute from the package.json root; must point to a string.

### \[name\].strategy `Required`

Must be `"name~version"`.

## `version`

A bare version string with no name in the data. The custom type's **key** is used as the dependency name.

```json title="package.json"
{
  "engines": {
    "node": "22.11.0"
  }
}
```

```json title=".synopkgrc.json"
{
  "customTypes": {
    "node": {
      "strategy": "version",
      "path": "engines.node"
    }
  }
}
```

Here the dependency is reported as `node` because that is the custom type's key.

### \[name\] `Required`

The name of the new dependency type you are adding to synopkg. Synopkg ships with built-in types like `prod`, `dev`, and `peer`; defining a custom type adds your chosen name to that list, ready to be referenced from:

1. `--dependency-types`
1. `versionGroup.dependencyTypes`
1. `semverGroup.dependencyTypes`
1. `dependencyGroup.dependencyTypes`

For the `version` strategy specifically, this name is also used as the dependency name in reports and grouping (since the data has no name field of its own).

### \[name\].path `Required`

The location in each package.json of the version string. Use dot notation for nested properties (eg. `engines.node`).

### \[name\].strategy `Required`

Must be `"version"`.

## `versionsByName`

A typical dependency object where keys are dependency names and values are version strings.

```json title="package.json"
{
  "dependencies": {
    "pnpm": "10.10.0",
    "prettier": "3.5.3"
  }
}
```

```json title=".synopkgrc.json"
{
  "customTypes": {
    "prod": {
      "strategy": "versionsByName",
      "path": "dependencies"
    }
  }
}
```

### \[name\] `Required`

The name of the new dependency type you are adding to synopkg. Synopkg ships with built-in types like `prod`, `dev`, and `peer`; defining a custom type adds your chosen name to that list, ready to be referenced from:

1. `--dependency-types`
1. `versionGroup.dependencyTypes`
1. `semverGroup.dependencyTypes`
1. `dependencyGroup.dependencyTypes`

### \[name\].path `Required`

The location in each package.json of the `{ "name": "version" }` object. Use dot notation for nested properties (eg. `dependencies`, `pnpm.overrides`).

Only two locations have their keys read as [pnpm override keys](REF_DEPENDENCY_TYPES#pnpm-override-keys), such as `qar@1>zoo`: `pnpm.overrides` in `package.json` and `overrides` in `pnpm-workspace.yaml`. Keys anywhere else are read as dependency names. pnpm 11 and later ignore `pnpm.overrides` in `package.json` and read overrides only from `pnpm-workspace.yaml`, which the default `pnpmOverrides` type reads, so a custom type for `pnpm.overrides` matters only to projects on older pnpm.

### \[name\].strategy `Required`

Must be `"versionsByName"`.

## Reading from pnpm-workspace.yaml

By default a custom type reads from each `package.json`. Set `source` to `"PnpmWorkspace"` to read from `pnpm-workspace.yaml` instead, which is how the built-in `pnpmOverrides` type is defined.

```yaml title="pnpm-workspace.yaml"
trustedDependencies:
  lodash: 4.17.21
```

```json title=".synopkgrc.json"
{
  "customTypes": {
    "trusted": {
      "strategy": "versionsByName",
      "path": "trustedDependencies",
      "source": "PnpmWorkspace"
    }
  }
}
```

### \[name\].source `Optional`

Which file the custom type reads from. One of `"PackageJson"` (the default) or `"PnpmWorkspace"`.
