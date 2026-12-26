## When this happens

- ✓ The package is matched by at least one [value group](../value-groups.md)
- ✘ The property exists, but the group gives it the value `null`

A property which a `"replace"` group removes because it does not list it is reported as [`PropertyIsNotInValueGroup`](STATUS_PROPERTY_IS_NOT_IN_VALUE_GROUP) instead.

When removing the property leaves an object empty, the property is reported, not the object: `.scripts.prepublish` in the example below, rather than `.scripts`.

## Example

In this example the value group is:

```json title=".synopkgrc.json"
{
  "valueGroups": [
    {
      "values": {
        "scripts.prepublish": null
      }
    }
  ]
}
```

```json title="This package.json..."
{
  "name": "my-package",
  "scripts": {
    "prepublish": "tsc"
  }
}
```

```json title="...is formatted as"
{
  "name": "my-package"
}
```

[`format --check`](../command/format.md) shows the value the property has, and that it will be removed:

```txt
✘ PropertyIsBannedByValueGroup at .scripts.prepublish "tsc" → (removed)
```

## Severity
