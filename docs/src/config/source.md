If for some reason you do not want to use the same files as your package manager, you can use the `source` config to provide an alternative list of [glob](https://github.com/isaacs/node-glob#glob-primer) patterns to override which package.json files synopkg will operate on.

## Polyrepos

In this example we have a directory on our machine called `my-projects` where we `git clone` all of the repositories we work on for our company.

Despite us not having a monorepo, a .synopkgrc.json placed alongside each `git clone` allows us to use synopkg to find and fix problems.

```json title="~/my-projects/.synopkgrc.json"
{
  "source": ["./*/package.json", "./*/packages/*/package.json"]
}
```
