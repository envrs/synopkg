Check for version mismatches in your monorepo. Reports dependencies that don't match your configuration rules and exits with status code 1 if issues are found. Use `fix` to resolve reported issues. Does not check formatting. Use `format --check` for that.

## Examples

```bash
# Find all issues in "dependencies" or "devDependencies"
synopkg lint --dependency-types prod,dev
# Only lint issues in "react" specifically
synopkg lint --dependencies react
# Look for issues in dependencies containing "react" in the name
synopkg lint --dependencies '**react**'
# Find issues in scoped packages only
synopkg lint --dependencies '@types/**'
# Find issues everywhere except "peerDependencies"
synopkg lint --dependency-types '!peer'
# Only look for issues where an exact version is used (eg "1.2.3")
synopkg lint --specifier-types exact
# Sort dependencies by how many times they are used
synopkg lint --sort count
# See more examples
synopkg lint --help
# See a short summary of options
synopkg lint -h
```

## Options

### --config `<file-path>`

### --dependencies `<dependency-name-pattern>`

### --dependency-types `<comma-separated-dependency-type-names>`

### --log-levels `<comma-separated-log-level-names>`

### --no-ansi

### --show `<comma-separated-detail-names>`

### --sort `<choice>`

### --source `<file-pattern>`

### --source-mode `<replace|extend>`

### --specifier-types `<comma-separated-specifier-type-names>`

### --help
