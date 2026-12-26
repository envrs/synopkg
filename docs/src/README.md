# Synopkg

Synopkg is a command-line tool for keeping dependency versions consistent across JavaScript monorepos.

It helps you:

- Find and fix dependency version mismatches.
- Enforce a single version policy, or partition dependencies with separate policies.
- Find and bump outdated versions from npm or private registries.
- Pin or ban specific dependencies.
- Enforce semver-range rules (including catalogs).
- Use local packages as version sources.
- Sort and format `package.json` files consistently.
- Migrate to and update pnpm/bun catalogs.

## Quick start

Run from the root of a monorepo:

```bash
npx synopkg list --dependency-types prod
```

Show command help:

```bash
npx synopkg lint --help
```

Install locally for a real project:

```bash
npm install synopkg --save-dev
npm exec synopkg -- list
```

## Core workflow

```bash
# Inspect dependencies
synopkg list --dependency-types prod --sort count

# Check for issues
synopkg lint --dependency-types prod

# Apply safe fixes
synopkg fix --dependency-types prod

# Update registry versions
synopkg update --dependency-types prod
```

> **Tip:** After `fix` or `update`, run your package manager (`npm install`, `pnpm install`, etc.) to refresh the lockfile.

## Documentation

- [Getting Started](guide/getting-started.md)
- [Commands](command.md)
- [Configuration](config/synopkgrc.md)
- [Version Groups](version-groups.md)
- [Reference](reference.md)

## Project status

- Canonical project identity (current/next release): `envrs/synopkg` (KhulnaSoft, Ltd production / maintainers staff).
- Planned after next version: migrate the project into the KhulnaSoft centralized project (URLs/ownership/docs cutover to be coordinated).
