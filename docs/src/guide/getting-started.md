Synopkg is a command-line tool for consistent dependency versions in large JavaScript Monorepos, it is used by [AWS](https://github.com/aws/aws-pdk), [Cloudflare](https://github.com/cloudflare/mcp-server-cloudflare), [DataDog](https://github.com/DataDog/datadog-ci), [Electron](https://github.com/electron/forge), [GoDaddy](https://github.com/godaddy/gasket), [Lottie](https://github.com/LottieFiles/dotlottie-web), [Microsoft](https://github.com/microsoft/fluentui), [PostHog](https://github.com/PostHog/posthog), [Qwik](https://github.com/QwikDev/qwik), [Raycast](https://github.com/raycast/extensions), [Salesforce](https://github.com/SalesforceCommerceCloud/pwa-kit), [TopTal](https://github.com/toptal/picasso), [Vercel](https://github.com/vercel/vercel), [VoltAgent](https://github.com/VoltAgent/voltagent), [WooCommerce](https://github.com/woocommerce/woocommerce) and others.

Some of the things it can do are:

- Find and fix dependency version mismatches.
- Enforce a single version policy, or create partitions with separate policies.
- Find and bump outdated versions from npm or your private registries.
- Ensure some dependencies always remain pinned at a specific version.
- Ban some dependencies from being used: anywhere, or in specific places.
- Define rules for where exact or loose semver ranges should be used, including in catalogs.
- Assign packages as the source of truth for specific dependencies' versions.
- Sort and format package.json files consistently.
- Auto-migrate all or parts of your repo to [pnpm catalogs](https://pnpm.io/catalogs) or [bun catalogs](https://bun.sh/docs/pm/catalogs).
- Bump outdated versions in catalogs.

## Try it

The fastest way to try synopkg is via [npx](https://docs.npmjs.com/cli/commands/npx).

```bash
npx synopkg list --dependency-types prod
```

Run this command from the root directory of a monorepo and it will list every dependency installed under a [`dependencies`](https://docs.npmjs.com/cli/v10/configuring-npm/package-json#dependencies) property of a package.json file in the project.

Synopkg uses your package manager's workspace configuration to locate your package.json files, or you can target specific files using the [`source`](../config/source.md) configuration or `--source` option.

For any given command, browse a summary of its options with `-h`

```bash
npx synopkg update -h
```

or display documentation and examples with `--help`

```bash
npx synopkg update --help
```

## Install

When setting up a project for real, install `synopkg` in [`devDependencies`](https://docs.npmjs.com/cli/v10/configuring-npm/package-json#devdependencies) so that everyone working on your project uses the same version.

```bash
npm install synopkg --save-dev
```

The locally installed binary can be run using [npm exec](https://docs.npmjs.com/cli/commands/npm-exec)

```bash
npm exec synopkg -- list
```

## Introduction

> **Note:**
The examples below assume synopkg is installed globally. Replace `synopkg` with `npx synopkg` if you haven't installed it or `npm exec synopkg` if you have installed it locally.

Let's see which dependencies we use the most.

```bash
synopkg list --dependency-types prod --sort count
```

Some of our dependencies might have [status codes](../reference.md) next to them, if our Terminal supports it we can command + click each error to view its documentation, or each filename to open the file.

To focus only on dependencies with errors, use `lint` instead of `list`.

```bash
synopkg lint --dependency-types prod
```

If the suggested changes look ok, we can autofix them.

```bash
synopkg fix --dependency-types prod
```

> **Tip:**
After running `fix` or `update`, run your package manager (`npm install`, `pnpm install`, etc.) to update your lockfile.

Or we could choose to only autofix one of them, for this example I've chosen `react`.

```bash
synopkg fix --dependency-types prod --dependencies react
```

All of synopkg's commands can be filtered in the same way, let's see if `react` needs updating.

```bash
synopkg update --check --dependencies react
```

Or list every dependency with `eslint` somewhere in the name.

```bash
synopkg list --dependencies '**eslint**'
```

Or every dependency published under the `@types` scope.

```bash
synopkg list --dependencies '@types/**'
```

We can find every dependency installed with an exact version number.

```bash
synopkg list --specifier-types exact
```

Or look for updates to [`devDependencies`](https://docs.npmjs.com/cli/v10/configuring-npm/package-json#devdependencies) where only the patch version is newer than what we have installed.

```bash
synopkg update --check --dependency-types dev --target patch
```

And by removing the `--check` option we can write the newer versions to our files.

```bash
synopkg update --dependencies react
```

Each command supports `--help` for examples and available options.

```bash
synopkg list --help
```

## Configuration

Create a [.synopkgrc](../config/synopkgrc.md) file in the root of your repo to customise behaviour. One way to get started is to focus on production dependencies, then gradually broaden out as you feel comfortable. This is done using [`Version Groups`](../version-groups.md).

```json title=".synopkgrc.json"
{
  "versionGroups": [
    {
      "label": "Sync all production dependencies",
      "dependencyTypes": ["prod"]
    },
    {
      "label": "Ignore everything else",
      "isIgnored": true
    }
  ]
}
```

Or you could focus on specific dependencies and fix those first:

```json title=".synopkgrc.json"
{
  "versionGroups": [
    {
      "label": "Sync react dependencies only",
      "dependencies": ["react", "react-dom"],
      "dependencyTypes": ["prod"]
    },
    {
      "label": "Ignore everything else",
      "isIgnored": true
    }
  ]
}
```

### `workspace:*` dependencies

This is a popular configuration which ensures that `workspace:*` is always used when you depend on a package which is developed in your monorepo.

```json title=".synopkgrc.json"
{
  "versionGroups": [
    {
      "label": "Use `workspace:*` protocol for local packages",
      // for packages developed in your monorepo
      "dependencies": ["$LOCAL"],
      // when they are installed as prod or dev dependencies
      "dependencyTypes": ["dev", "prod"],
      // always use the workspace protocol to reference them
      "pinVersion": "workspace:*"
    },
    {
      "label": "Ignore everything else",
      "isIgnored": true
    }
  ]
}
```

## Further reading

1. Read the [`Peer Dependencies`](GUIDE_PEER_DEPENDENCIES) guide if your projects uses them, it will be important to understand them from a version consistency point of view.
1. [`Semver Groups`](../semver-groups.md) configuration lets you ensure for example that version numbers in `devDependencies` always use `^` while `dependencies` always use `~`.
1. With [`Version Groups`](../version-groups.md) configuration you can slice up your packages and dependencies in a lot of different ways. Each group can have different versioning policies to the rest of the repo, but are each kept internally consistent and valid according to their own rules.
