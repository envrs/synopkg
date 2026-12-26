When using the [update](../command/update.md) command, a list of packages exempt from the [minimumReleaseAge](../config/minimum-release-age.md) filter. Each entry is one of:

- an exact name, such as `left-pad`
- a glob, such as `@myorg/*`
- `name@<versions>`, where versions are exact versions joined by `||`, or a semver range

A versioned entry exempts only the matching versions. Exempt versions skip the age filter. A package exempted entirely, by an entry with no versions, also gets no warning when its registry sends no publish times. Entries match the registry package name, so for an `npm:@jsr/...` alias it is the registry name which counts. `!` negation is not supported.

When the [rcfile](../config/synopkgrc.md) sets this list, even to `[]`, it replaces the inherited list. Otherwise it is inherited from the detected package manager, in the same way as [minimumReleaseAge](../config/minimum-release-age.md):

| Package manager | Key                                           | Notes                                                                                                                                          |
| --------------- | --------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| pnpm            | `minimumReleaseAgeExclude`                    | in `pnpm-workspace.yaml`                                                                                                                       |
| npm             | `min-release-age-exclude`                     | in `.npmrc`, one `min-release-age-exclude[]=` line per entry. A plain `min-release-age-exclude=` names one package, and when repeated only the last counts, as in npm. The project list replaces the user list                                               |
| Yarn Berry      | `npmPreapprovedPackages`                      | merged across every `.yarnrc.yml`, as Yarn does. `{onConflict}` markers are rejected, and `name@npm:...` is an error as Yarn never matches it |
| Bun             | `minimumReleaseAgeExcludes` under `[install]` | exact names and exact versions only. A glob or range is an error. An empty project array keeps the global list                                 |

An invalid entry fails [update](../command/update.md) with `Invalid <key> in <source>`, where the key is the package manager's own name for the list (such as `npmPreapprovedPackages`) and the source is a file path, unless the rcfile sets the list. Other commands are unaffected.

## Default value

```json title=".synopkgrc.json"
{
  "minimumReleaseAgeExclude": []
}
```

When omitted, the list inherited from your package manager is used, which is empty if none is set.

## Examples

Exempt a scope, one package, and specific versions:

```json title=".synopkgrc.json"
{
  "minimumReleaseAgeExclude": ["@myorg/*", "left-pad", "react@18.3.1 || 18.3.0", "typescript@^5.4.0"]
}
```

Ignore the list inherited from your package manager and exempt nothing:

```json title=".synopkgrc.json"
{
  "minimumReleaseAgeExclude": []
}
```

Inherit the list from pnpm by omitting it from the rcfile:

```yaml title="pnpm-workspace.yaml"
minimumReleaseAgeExclude:
  - "@myorg/*"
  - left-pad
```
