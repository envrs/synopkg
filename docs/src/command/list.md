List all dependencies in your monorepo with their versions and locations. Shows which dependencies have mismatches, are ignored, or follow your rules. Use this to explore what's installed before running `lint` or `fix`.

## Examples

```bash
# Sort dependencies by how many times they are used
synopkg list --sort count
# Show every instance of each dependency, not just their names
synopkg list --show instances
# Show dependencies ignored in your synopkg config
synopkg list --show ignored
# Show highest level of detail
synopkg list --show all
# Choose only some values
synopkg list --show hints,statuses
# List all "peerDependencies"
synopkg list --dependency-types peer
# List all types packages
synopkg list --dependencies '@types/**'
# List instances of an exact version being used as a peer dependency
synopkg list --specifier-types exact --show instances --dependency-types peer
# See more examples
synopkg list --help
# See a short summary of options
synopkg list -h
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
