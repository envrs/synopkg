## When this happens

- ✓ [`sortPackages`](`sort-packages`) is enabled, or [`sortFirst`](../config/sort-first.md) names at least one property
- ✘ The top-level properties are not in that order: those named in `sortFirst` first, in the order given, followed by the rest in alphabetical order when `sortPackages` is enabled

## Example

```json title="This package.json..."
{
  "version": "1.0.0",
  "name": "my-package",
  "license": "MIT",
  "author": "Jo"
}
```

```json title="...is formatted as"
{
  "name": "my-package",
  "version": "1.0.0",
  "author": "Jo",
  "license": "MIT"
}
```

## Severity
