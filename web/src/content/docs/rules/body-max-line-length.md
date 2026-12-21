---
title: Body Max Line Length
description: Check if each line of the body is less than or equal to the specified length
---

* Default:
  * Level: `ignore`

Each line of the body is checked on its own. To limit the whole body instead, use the [body-max-length](/commitlint-rs/rules/body-max-length) rule.

In this page, we will use the following commit message as an example.

```yaml
rules:
  body-max-line-length:
    level: error
    length: 20
```

## ❌ Bad

```console
feat(cli): add new flag

This line of the body is longer than 20 characters.
```

## ✅ Good

```console
feat(cli): add new flag

Add the --dry-run
flag to the CLI.
```

## Example

### Each line of the body should be less than or equal to 72

```yaml
rules:
  body-max-line-length:
    level: error
    length: 72
```
