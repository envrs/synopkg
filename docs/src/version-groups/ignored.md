Have synopkg ignore these dependencies completely.

Defining version groups for dependencies you know you can easily fix, followed by a catch-all Ignored Version Group as the last member of your `versionGroups` array is a good way to incrementally adopt synopkg. A catch-all group has no `dependencies`, so it does not take [scoped overrides](`scoped-override`), which stay [IsScopedOverride](STATUS_IS_SCOPED_OVERRIDE).

## Configuration

### isIgnored `Required`

This property activates this behaviour for a given Version Group.

```json title=".synopkgrc.json"
{
  "versionGroups": [
    {
      "dependencies": ["keep-walking"],
      "isIgnored": true
    }
  ]
}
```

### dependencies `Optional`

### dependencyTypes `Optional`

### specifierTypes `Optional`

### label `Optional`

### packages `Optional`

### severity

An Ignored group emits no statuses to tune. A `severity` map written here is accepted and silently discarded. Set [`isIgnored`](#isignored-) to `false` and pick a different group type if you want to control how issues are reported.

## Status Codes

These are all the issues that a {frontmatter.title} Version Group can find:

### Valid

- [IsIgnored](STATUS_IS_IGNORED)
