## When this happens

- ✓ [`formatBugs`](../config/format-bugs.md) is enabled
- ✘ The `bugs` property is an object whose only property is `url`

## Example

```json title="This package.json..."
{
  "bugs": {
    "url": "https://github.com/User/repo/issues"
  }
}
```

```json title="...is formatted as"
{
  "bugs": "https://github.com/User/repo/issues"
}
```

## Severity
