[Suspect](reference.md_SUSPECT) status codes are reported as warnings and do not affect the exit code. With `strict: true` they are reported as errors and `lint` and `fix` exit 1. An explicit entry in a group's [severity](REF_SEVERITY) map always wins over this default.

## Default Value

```json title=".synopkgrc.json"
{
  "strict": false
}
```
