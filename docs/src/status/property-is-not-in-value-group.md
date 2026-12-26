## When this happens

- ✓ The package is matched by at least one [value group](../value-groups.md) with [`"strategy": "replace"`](../value-groups.md#strategy)
- ✘ The property is within an object the group gives, but is not one of the keys the group gives that object

## Example

In this example the value group is:

```json title=".synopkgrc.json"
{
  "valueGroups": [
    {
      "strategy": "replace",
      "values": {
        "scripts": {
          "build": "tsc"
        }
      }
    }
  ]
}
```

```json title="This package.json..."
{
  "name": "my-package",
  "scripts": {
    "build": "tsc",
    "lint": "eslint"
  }
}
```

```json title="...is formatted as"
{
  "name": "my-package",
  "scripts": {
    "build": "tsc"
  }
}
```

[`format --check`](../command/format.md) shows the value the property has, and that it will be removed:

```txt
✘ PropertyIsNotInValueGroup at .scripts.lint "eslint" → (removed)
```

## Severity

Configurable via [`severity`](../value-groups.md#severity) on a value group. [`format`](../command/format.md) removes the property whatever its severity, and any object left empty by its removal which the group also removes. The severity decides how [`format --check`](../command/format.md) treats it:

| Value     | Effect                                      |
| --------- | ------------------------------------------- |
| `"fix"`   | Default. Show as error; exits 1.            |
| `"warn"`  | Show as warning; does not affect exit code. |
| `"error"` | Show as error; exits 1.                     |

[`strict`](../config/strict.md) does not change it. When more than one value group removes the property, the severity of the last of them is used.
