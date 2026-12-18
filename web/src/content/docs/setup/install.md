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

## Using Docker

Commitlint is also available as a Docker image.
You can pull it from [Docker Hub](https://hub.docker.com/repository/docker/1915keke/commitlint).

```console
echo "feat: add search" | docker run --rm -i 1915keke/commitlint
```

The image contains only the `commitlint` binary. To lint the latest commit, run `git log` outside the container and pipe the message to `commitlint`.

```console
git log -1 --format=%B | docker run --rm -i 1915keke/commitlint
```

For commit ranges (`--from` and `--to`), run `commitlint` on a system with Git installed.

See all available tags [here](https://hub.docker.com/repository/docker/1915keke/commitlint/tags?page=1&ordering=last_updated).
