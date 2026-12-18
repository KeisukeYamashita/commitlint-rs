# syntax=docker/dockerfile:1
FROM rust:1.100.1-alpine3.25 AS builder
WORKDIR /app

RUN apk add --no-cache musl-dev

COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    cargo build --locked --release --package commitlint-rs

FROM scratch
LABEL maintainer="KeisukeYamashita <19yamashita15@gmail.com>"
COPY --from=builder /app/target/release/commitlint /usr/local/bin/commitlint
USER 65532:65532
RUN ["/usr/local/bin/commitlint", "--version"]

ENTRYPOINT ["/usr/local/bin/commitlint"]
