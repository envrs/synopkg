Format package.json files in your monorepo. Sorts fields into consistent order and alphabetises nested fields. Use this to maintain readable, diff-friendly package.json files. Also gives packages the values set by your [value groups](../value-groups.md). Does not change version numbers. Use `fix` for that.

## Examples

```bash
# Fix every formatting issue in the monorepo
synopkg format
# List all formatting issues in the monorepo
synopkg format --check
# Check the formatting of one package
synopkg format --check --source 'packages/pingu/package.json'
# See more examples
synopkg format --help
# See a short summary of options
synopkg format -h
```

## Options

### --check

### --config `<file-path>`

### --dry-run

### --log-levels `<comma-separated-log-level-names>`

### --no-ansi

### --reporter `<reporter-name>`

### --source `<file-pattern>`

### --source-mode `<replace|extend>`

### --help
