---
title: Usage
description: How to run commitlint from the command line, a Git hook and CI
---

## Choosing the commit messages to lint

Commitlint reads the commit messages from the first source that applies:

1. The file given with `--edit`
2. The commit range given with `--from` and `--to`
3. Standard input, when it is redirected or piped
4. `.git/COMMIT_EDITMSG`, when standard input is a terminal

```console
# A message from standard input
echo "feat(cli): add new flag" | commitlint

# A message in a file
commitlint --edit .git/COMMIT_EDITMSG

# The latest commit
commitlint --from HEAD~1

# All commits on your branch that are not on main
commitlint --from main

# The commits between two revisions
commitlint --from v0.2.0 --to v0.2.5
```

`--from` is not part of the range and `--to` is. `--to` defaults to `HEAD`. Merge commits in a range are skipped.

When reading a file, Commitlint ignores lines starting with `#` and stops at the scissors line before a verbose Git diff. This uses the default Git comment character. Standard input and commit ranges keep those lines.

By default, Commitlint skips subjects that start with `fixup! `, `squash! ` or `amend! ` (including the space). Set [`default-ignores` to `false`](/commitlint-rs/config/default) to check these commits in CI.

## Options

| Option | Description |
| --- | --- |
| `-g`, `--config <CONFIG>` | Path to the [configuration file](/commitlint-rs/config/configuration) |
| `-d`, `--cwd <CWD>` | Directory of the Git repository (default: `.`) |
| `-e`, `--edit <EDIT>` | Read the commit message from a file |
| `-f`, `--from <FROM>` | Lower bound of the commit range (exclusive) |
| `-t`, `--to <TO>` | Upper bound of the commit range (inclusive, default: `HEAD`) |
| `--print-config` | Print the resolved configuration before linting |
| `-h`, `--help` | Print help |
| `-V`, `--version` | Print version |

## Output and exit status

Rules with the `error` level are printed to standard error and rules with the `warning` level are printed to standard output.

| Exit status | Meaning |
| --- | --- |
| `0` | No error was found. Warnings do not change the exit status |
| `1` | At least one error was found, or the configuration or the commit messages could not be read |
| `2` | The command line options are invalid |

## Git hook

Lint every commit message before the commit is created with a `commit-msg` hook. Save the following as `.git/hooks/commit-msg` and make it executable with `chmod +x .git/hooks/commit-msg`.

```sh
#!/bin/sh
commitlint --edit "$1"
```

:::tip

When the hook rejects a commit, Git keeps your message in `.git/COMMIT_EDITMSG`. Run `git commit --edit --file .git/COMMIT_EDITMSG` to fix it without typing it again.

:::

## GitHub Actions

Check the non-merge commits in a pull request using the configured rules and ignores.

```yaml
name: Commitlint
on: pull_request

jobs:
  commitlint:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
        with:
          persist-credentials: false
          fetch-depth: 0 # Commitlint reads the commits of the pull request
      - run: cargo install commitlint-rs --locked
      - run: commitlint --from "$BASE" --to "$HEAD"
        env:
          BASE: ${{ github.event.pull_request.base.sha }}
          HEAD: ${{ github.event.pull_request.head.sha }}
```
