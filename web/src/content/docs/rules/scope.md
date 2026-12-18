---
title: Scope
description: Allowlist for scopes
---

* Default: `ignore`

Both `options` and `optional` are required.

In this example, we assumed that you have a project with the following scopes:

```yaml
rules:
  scope:
    level: error
    optional: false
    options:
      - api
      - web
```

## ❌ Bad

```console
chore(cli): fix typo
=> scope cli is not allowed. Only ["api", "web"] are allowed
```

## ✅ Good

```console
chore(api): fix typo
```

## Example

### Only allow scopes `api` and `web`

```yaml
rules:
  scope:
    level: error
    optional: false
    options:
      - api
      - web
```

### Optional scopes `api` and `web`

```yaml
rules:
  scope:
    level: error
    optional: true
    options:
      - api
```

With this configuration, `feat(api): xxx` and `feat: xxx` are valid commits.

### Disallow all scopes

```yaml
rules:
  scope:
    level: error
    optional: false
    options: []
  scope-empty:
    level: ignore
```
