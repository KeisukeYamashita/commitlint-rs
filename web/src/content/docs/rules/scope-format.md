---
title: Scope format
description: Check if the scope format is valid
---

* Default:`ignore`

In this page, we will use the following commit message as an example.

```yaml
rules:
  scope-format:
    level: error
    format: ^[a-z]*$
```

A commit without a scope passes this rule. Use the [scope](/commitlint-rs/rules/scope) or [scope-empty](/commitlint-rs/rules/scope-empty) rule to require a scope.

## ❌ Bad

```console
feat(Cli): added a new flag
```

## ✅ Good

```console
feat(cli): added a new flag
```

## Example

### Scope must contain only lowercase letters

```yaml
rules:
  scope-format:
    level: error
    format: ^[a-z]*$
```
