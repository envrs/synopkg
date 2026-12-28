export const allDocs = await getCollection("docs");
export const pages = allDocs
  .filter(
    (doc) => doc.id.startsWith("update-groups/") && doc.id !== "update-groups",
  )
  .sort((a, b) => a.data.title.localeCompare(b.data.title));

Update groups give you per-dependency control over what counts as an eligible registry update for the [update](command/update.md) command. Use them to clamp some dependencies to patch-only updates, others to minor, and to opt specific dependencies out of update consideration entirely.

## How groups are assigned

When synopkg reads each [instance](`instance`) of a [dependency](`dependency`), it walks through your `updateGroups` array in source code order until it finds a match. The first match wins and synopkg stops searching.

An instance can match at most one update group. Instances which do not match any group fall through to the CLI's `--target` value (which defaults to `latest`).

A [scoped override](`scoped-override`) is only selected by a `dependencies` pattern that matches its [key](reference/glossary.md), such as `qar@1>zoo` or `**>zoo`. Unless an update group or [`--dependencies`](command/update.md#--dependencies) selects it this way, it is not offered updates and stays [IsScopedOverride](STATUS_IS_SCOPED_OVERRIDE).

## When --target is set

When both the CLI's `--target` flag and a matched group's `target` apply to the same instance, the **stricter** of the two wins.

| CLI `--target` | Group `target` | Effective |
| -------------- | -------------- | --------- |
| `latest`       | `patch`        | `patch`   |
| `latest`       | `minor`        | `minor`   |
| `minor`        | `patch`        | `patch`   |
| `patch`        | `latest`       | `patch`   |

This means you can safely set the CLI default to `latest` and use update groups to opt individual dependencies into stricter rules, without the CLI ever loosening a group's policy.

## Examples

```jsonc title=".synopkgrc.json"
{
  "updateGroups": [
    // Storybook bumps tend to be coordinated; only ever take patch updates.
    {
      "dependencies": ["storybook", "@storybook/**"],
      "target": "patch",
    },
    // Dev tooling can move freely on minor.
    {
      "dependencyTypes": ["dev"],
      "target": "minor",
    },
    // Production deps stay on patch only.
    {
      "dependencyTypes": ["prod"],
      "target": "patch",
    },
    // Peer dependencies are owned by consumers; never update them.
    {
      "dependencyTypes": ["peer"],
      "isIgnored": true,
    },
  ],
}
```

## Default values

Any properties of an update group that are omitted will match-all by default, so the two examples below are equivalent. Neither selects a scoped override, because neither has a `dependencies` pattern that matches its key.

```json
{
  "updateGroups": [
    {
      "target": "patch"
    }
  ]
}
```

```json
{
  "updateGroups": [
    {
      "dependencies": ["**"],
      "dependencyTypes": ["**"],
      "packages": ["**"],
      "specifierTypes": ["**"],
      "target": "patch"
    }
  ]
}
```

## Variants

  {pages.map((page) => (
    
  ))}
