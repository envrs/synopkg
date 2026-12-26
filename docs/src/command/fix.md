Fix version mismatches in your monorepo. When the same dependency has different versions across packages, `fix` updates them to match your configuration rules. Use this to resolve issues reported by `lint`. Does not fix formatting. Use `format` for that.

## Examples

```bash
# Preview changes without modifying files
synopkg fix --dry-run
# Fix only dependencies and devDependencies (exclude peer)
synopkg fix --dependency-types prod,dev
# Fix inconsistencies with exact versions only (eg "1.2.3", not "^1.2.3")
synopkg fix --specifier-types exact
# Fix issues in "react" across all packages
synopkg fix --dependencies react
# Fix scoped packages like @types/* but exclude others
synopkg fix --dependencies '@types/**'
# See more examples
synopkg fix --help
# See a short summary of options
synopkg fix -h
```

## Options

### --config `<file-path>`

### --dependencies `<dependency-name-pattern>`

### --dependency-types `<comma-separated-dependency-type-names>`

### --dry-run

### --log-levels `<comma-separated-log-level-names>`

### --no-ansi

### --reporter `<reporter-name>`

### --show `<comma-separated-detail-names>`

### --sort `<choice>`

### --source `<file-pattern>`

### --source-mode `<replace|extend>`

### --specifier-types `<comma-separated-specifier-type-names>`

### --help
