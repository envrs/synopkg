Allow many dependencies to be interpreted as one.

## Example

Treat all dependencies from the [AWS SDK for JavaScript](https://aws.amazon.com/sdk-for-javascript/) as if they were all instances of a single dependency called `aws-sdk-dependencies`.

```jsonc title=".synopkgrc.json"
{
  "dependencyGroups": [
    {
      "dependencies": ["@aws-sdk/**"],
      "aliasName": "aws-sdk-dependencies",
    },
  ],
}
```

With the above config: "@aws-sdk/core", "@aws-sdk/middleware-logger" etc will be treated as if they were one dependency, so any differences in their versions will be caught in the usual way.

For catalogs, an alias decides which catalog the dependencies use, but each package still gets its own version. If the alias covers `react` and `react-dom`, `fix` adds each to the catalog with its own version.

## Configuration

### aliasName `Required`

The name to use in place of the originals when referring to this group of merged dependencies.

When assigning this new dependency to version/semver groups etc, use the **aliasName** instead of the original name.

A [scoped override](`scoped-override`) joins the group only when `dependencies` matches its [key](../reference/glossary.md), such as `qar@1>zoo` or `**>zoo`. Later groups can then select it through `dependencies` by the **aliasName**, but not with no `dependencies`. A group whose `dependencies` names only `zoo` leaves its scoped overrides out.

### dependencies `Optional`

### dependencyTypes `Optional`

### specifierTypes `Optional`

### label `Optional`

### packages `Optional`
