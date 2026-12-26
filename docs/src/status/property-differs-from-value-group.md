## When this happens

- ✓ The package is matched by at least one [value group](../value-groups.md)
- ✘ A property the group gives a value to is missing, or has a different value

## Example

In this example the value group is:

```json title=".synopkgrc.json"
{
  "valueGroups": [
    {
      "values": {
        "license": "MIT"
      }
    }
  ]
}
```

```json title="This package.json..."
{
  "name": "my-package",
  "license": "ISC"
}
```

```json title="...is formatted as"
{
  "name": "my-package",
  "license": "MIT"
}
```

## Severity
