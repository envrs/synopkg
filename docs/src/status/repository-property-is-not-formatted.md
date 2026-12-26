## When this happens

- ✓ [`formatRepository`](../config/format-repository.md) is enabled
- ✓ The `repository` property has no `directory`
- ✘ The `repository` property is an object with a `url`

## Example

```json title="This package.json..."
{
  "repository": {
    "type": "git",
    "url": "git://github.com/User/repo"
  }
}
```

```json title="...is formatted as"
{
  "repository": "User/repo"
}
```

## Severity
