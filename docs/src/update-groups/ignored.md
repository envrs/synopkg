Skip these dependencies entirely when looking for registry updates. Matched instances are reported as valid and are not offered as candidates by the [update](../command/update.md) command, even when newer versions exist on the registry. When every instance of a dependency is matched, no registry request is made for it. If only some instances are matched, the dependency is still looked up for the rest.

A common use is opting peer dependencies out of updates, since the consuming project (not the publisher) owns the peer range.

## Configuration

### isIgnored `Required`

This property activates this behaviour for a given Update Group.

```json title=".synopkgrc.json"
{
  "updateGroups": [
    {
      "dependencyTypes": ["peer"],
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
