When synopkg writes to package.json files, determines which characters to indent the JSON with.

## Default value

Unset. Synopkg detects the indentation each file already uses and preserves it, falling back to two spaces only when a file has none to detect. Set `indent` to force one style everywhere.

## Example

```json title=".synopkgrc.json"
{
  "indent": "    "
}
```
