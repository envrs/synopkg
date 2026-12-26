When using the `format` command, enables formatting of the `bugs` field of `package.json` into a shorthand format. Only a `bugs` object whose sole property is `url` is shortened, so that nothing else, such as an `email`, is lost.

```json title="This package.json..."
{
  "bugs": {
    "url": "https://github.com/User/repo/issues"
  }
}
```

```json title="...would be formatted as"
{
  "bugs": "https://github.com/User/repo/issues"
}
```

## Default value

```json title=".synopkgrc.json"
{
  "formatBugs": false
}
```
