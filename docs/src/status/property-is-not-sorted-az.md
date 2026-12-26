## When this happens

- ✓ The property is named in [`sortAz`](`sort-az`)
- ✘ The keys of the object, or the items of the array, are not in alphabetical order

## Example

```json title="This package.json..."
{
  "keywords": ["sync", "monorepo"]
}
```

```json title="...is formatted as"
{
  "keywords": ["monorepo", "sync"]
}
```

## Severity
