Export dependency data from your monorepo as JSON. Outputs one line per dependency instance with version, location, and status information. Use with tools like [`jq`](https://jqlang.org/) to analyse, filter, or pipe into other programs.

> **Tip:**
The [fix](../command/fix.md) and [format](../command/format.md) commands also support `--reporter json` for machine-readable output of their results. Use `synopkg fix --reporter json` for fixable version mismatches or `synopkg format --reporter json` for formatting issues.

## Examples

```bash
# Output all dependencies as JSON
synopkg json
# Output only AWS SDK dependencies
synopkg json --dependencies '@aws-sdk/**'
# Count dependencies by type
synopkg json | jq -r '.dependencyType' | sort | uniq -c
# See more examples
synopkg json --help
# See a short summary of options
synopkg json -h
```

## TypeScript

Each instance printed by `synopkg json` has the type [`JsonOutput`](https://github.com/search?q=repo%3Aenvrs%2Fsynopkg%20%2FJsonOutput%2F%20path%3Anpm%2Fsynopkg.ts&type=code)

The `key` field is the [key](../reference/glossary.md) the instance is written under within its dependency type, such as `qar@1>zoo` for a pnpm override. For a nested npm override it is the keys on its path joined with `>`. For an ordinary dependency it equals `dependency`.

## Options

### --config `<file-path>`

### --dependencies `<dependency-name-pattern>`

### --dependency-types `<comma-separated-dependency-type-names>`

### --log-levels `<comma-separated-log-level-names>`

### --no-ansi

### --sort `<choice>`

### --source `<file-pattern>`

### --source-mode `<replace|extend>`

### --specifier-types `<comma-separated-specifier-type-names>`

### --help
