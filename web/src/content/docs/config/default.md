---
title: Default Rules
description: List of the default rules
---

If you don't specify any configuration file and you don't have any commitlint configuration files in your environment, the CLI will use the default configurations of each rules describes in this page.

:::tip

You can also check the default values on the page of each rule.

:::

```yaml
rules:
  description-empty: # Description shouldn't be empty
    level: error
  subject-empty: # Subject line should exist
    level: error
  type-empty: # Type must not be empty
    level: error
```

## Commits that are not linted

Commits whose subject starts with `fixup!`, `squash!` or `amend!` are skipped. `git commit --fixup` and `git commit --squash` create them, and `git rebase --autosquash` folds them into the commit they target.

Set `default-ignores` to `false` to lint them as well, for example when these commits must not reach your main branch.

```yaml
default-ignores: false
rules:
  type-empty:
    level: error
```
