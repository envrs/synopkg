Every [status code](../reference.md) synopkg assigns has a default treatment: some can be auto-fixed and others are errors or warnings that need to be fixed manually. The optional `severity` map on a [version group](../version-groups.md) lets you override that behaviour for the dependencies the group matches. A [value group](../value-groups.md#severity) has its own `severity` map, for the one format status it can configure.

```jsonc title=".synopkgrc.json"
{
  "versionGroups": [
    {
      "label": "Don't auto-delete banned dependencies, fail CI instead",
      "dependencies": ["lodash", "moment"],
      "isBanned": true,
      "severity": {
        "IsBanned": "error",
      },
    },
    {
      "label": "Override synopkg's refusal to rewrite .version",
      "dependencies": ["my-pkg"],
      "dependencyTypes": ["local"],
      "pinVersion": "1.0.0",
      "severity": {
        "RefuseToPinLocal": "fix",
      },
    },
    {
      "label": "Don't auto-fix missing catalog entries, warn instead",
      "policy": "catalog",
      "severity": {
        "MissingFromCatalog": "warn",
      },
    },
  ],
}
```

## Possible Values

| Value     | [`fix`](../command/fix.md)              | [`lint`](../command/lint.md)  |
| --------- | --------------------------------- | ----------------------- |
| `"fix"`   | Fix, exit 0                       | Display error, exit 1   |
| `"warn"`  | Display warning, exit 0           | Display warning, exit 0 |
| `"error"` | Do not fix, display error, exit 1 | Display error, exit 1   |

## Default Values

When a status has no explicit entry in the map, synopkg falls back to a default appropriate for its kind:

| Status Code Type                                                                                  | Configurable? | Default severity |
| ------------------------------------------------------------------------------------------------- | ------------- | ---------------- |
| [Valid](reference.md_VALID)                                                                   | no            | n/a              |
| [Fixable](reference.md_FIXABLE)                                                               | yes           | `"fix"`          |
| [Unfixable](reference.md_UNFIXABLE)                                                           | no            | `"error"`        |
| [RefuseToPinLocal](STATUS_REFUSE_TO_PIN_LOCAL) / [RefuseToSnapLocal](STATUS_REFUSE_TO_SNAP_LOCAL) | yes           | `"warn"`         |
| [Suspect](reference.md_SUSPECT)                                                               | no            | `"warn"`         |
| [Conflict](reference.md_CONFLICT) (between version + semver groups)                           | no            | `"error"`        |

[`strict: true`](../config/strict.md) escalates every unconfigured Suspect default from `"warn"` to `"error"`. It does not touch Fixable defaults, and explicit severity always wins: `"RefuseToPinLocal": "warn"` stays `"warn"` even under `strict: true`.

## Excluded Values

A few status codes are deliberately not configurable:

- `DiffersToNpmRegistry` is owned by [`updateGroups`](../update-groups.md). Registry-update behaviour is tuned there, not via severity. Writing it as a severity key fails with `InvalidSeverityKey`.
- Unfixable and Conflict statuses are always `"error"`. They represent ambiguity that severity cannot resolve: synopkg has no fix to apply and silencing them would hide real problems.
