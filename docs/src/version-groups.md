export const allDocs = await getCollection("docs");
export const pages = allDocs
  .filter(
    (doc) =>
      doc.id.startsWith("version-groups/") && doc.id !== "version-groups",
  )
  .sort((a, b) => a.data.title.localeCompare(b.data.title));

Version groups split your project into isolated sections, each with their own policy for how versions should be managed.

Without any configuration, your entire monorepo is one big [Highest Semver](VERSION_GROUP_HIGHEST_SEMVER) version group, but there are situations where you will want to break it up.

## How groups are assigned

When synopkg reads each [instance](`instance`) of a [dependency](`dependency`), it walks through your `versionGroups` array in source code order until it finds a match. The first match wins and synopkg stops searching.

An instance can only belong to one Version Group, and the type of group it belongs to defines the rules that form its version policy.

If an instance doesn't match any of your version groups, or you don't have any, they are assigned to a default [Highest Semver](VERSION_GROUP_HIGHEST_SEMVER) version group which applies to everything not already assigned to something more specific.

A [scoped override](`scoped-override`) is only selected by a `dependencies` pattern that matches its [key](reference/glossary.md), such as `qar@1>zoo` or `**>zoo`. Otherwise it goes to the default group, where synopkg reports it as [IsScopedOverride](STATUS_IS_SCOPED_OVERRIDE) and leaves it unchanged.

Order your groups by most specific first to most general last, otherwise the generic groups will always win and the specific groups will never be read.

```json title=".synopkgrc.json"
{
  "versionGroups": [
    {
      "label": "Please use lodash instead of underscore",
      "dependencies": ["underscore"],
      "isBanned": true
    },
    {
      "label": "Ignore everything else",
      "isIgnored": true
    }
  ]
}
```

## Default values

Any properties of a version group that are omitted will match-all by default, so the two examples in the tabs below are equivalent. Neither selects a scoped override, because neither has a `dependencies` pattern that matches its key.

```json
{
  "versionGroups": [
    {
      "label": "Ignore everything",
      "isIgnored": true
    }
  ]
}
```

```json
{
  "versionGroups": [
    {
      "label": "Ignore everything",
      "dependencies": ["**"],
      "dependencyTypes": ["**"],
      "packages": ["**"],
      "specifierTypes": ["**"],
      "isIgnored": true
    }
  ]
}
```

## Variants

  {pages.map((page) => (
    
  ))}
