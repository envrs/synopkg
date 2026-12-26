## When this happens

- ✓ [`sortExports`](`sort-exports`) names at least one condition
- ✘ The conditions in `exports`, at any depth, are not in the order `sortExports` gives

## Example

```json title="This package.json..."
{
  "exports": {
    "require": "./index.cjs",
    "import": "./index.mjs",
    "types": "./index.d.ts"
  }
}
```

```json title="...is formatted as"
{
  "exports": {
    "types": "./index.d.ts",
    "import": "./index.mjs",
    "require": "./index.cjs"
  }
}
```

## Severity
