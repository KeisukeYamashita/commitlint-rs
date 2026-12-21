---
title: Installation
description: Guide how to install commitlint to your project
---

## Using `cargo` CLI

Commitlint is written in Rust so you can install it using `cargo` CLI:

```console
cargo install commitlint-rs
```

After that, you will be able to run the `commitlint` command.

```console
commitlint --help
```

## Using Cargo Binary Install

You can also use Binstall ([cargo-bins/cargo-binstall](https://github.com/cargo-bins/cargo-binstall)) to install the CLI

```console
cargo binstall commitlint-rs
```

## Using pre-commit

[pre-commit](https://pre-commit.com) can build and run Commitlint as a `commit-msg` hook. It needs Cargo to build the binary. Until v0.2.6 is released, set `rev` to a full commit SHA from `main` that includes this fix. Add the hook to your `.pre-commit-config.yaml`:

```yaml
default_install_hook_types: [pre-commit, commit-msg]
repos:
  - repo: https://github.com/KeisukeYamashita/commitlint-rs
    rev: v0.2.6 # Use v0.2.6 or a later release
    hooks:
      - id: commitlint
```

Then install the hooks:

```console
pre-commit install --install-hooks
```

## Using Docker

Commitlint is also available as a Docker image.
You can pull it from [Docker Hub](https://hub.docker.com/r/1915keke/commitlint).

```console
echo "feat: add search" | docker run --rm -i 1915keke/commitlint
```

The image contains only the `commitlint` binary. To lint the latest commit, run `git log` outside the container and pipe the message to `commitlint`.

```console
git log -1 --format=%B | docker run --rm -i 1915keke/commitlint
```

For commit ranges (`--from` and `--to`), run `commitlint` on a system with Git installed.

See all available tags [here](https://hub.docker.com/r/1915keke/commitlint/tags).
