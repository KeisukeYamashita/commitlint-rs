# Conventional Commits regression suite

Run these commands from the workspace root. The existing CI jobs run the Rust
tests and both Bats tags. No network service or GitHub account is required.

```sh
cargo test --locked -p commitlint-rs --test conventional_commits
cargo test --locked --workspace --all-features
cargo build --locked --release -p commitlint-rs
PATH="$PWD/target/release:$PATH" bats cli/e2e
```

## What to test

Use [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/#specification)
as the reference. The examples in the suite exercise all seven example forms
with local fixture text.

| Specification | Regression cases |
| --- | --- |
| 1, 4, 5, 14 | Header combinations, Unicode and custom types, scope syntax, exact separators, empty fields |
| 2, 3, 11 | Feature, fix and breaking-change messages. Reviewers must assess whether a change actually adds a feature, fixes a bug or breaks compatibility. |
| 6, 7 | Blank line, paragraph boundaries, indentation, CRLF, long bodies and body length |
| 8–10 | Footer-only messages, both separators, continuations, order, duplicate keys and ordinary prose |
| 11–13, 16 | Header marker, both uppercase footer spellings, combinations, malformed markers and explicit descriptions |
| 15 | Case-insensitive type and scope options and footer lookup. User-supplied format regexes still see the original text. |

Add a failing input to the closest table in `conventional_commits.rs` before
fixing a parser regression. Use `check` to compare the CLI validation path with
the owned `Message` API. For valid inputs, also check the fields returned by
`parser::parse`. Add command-level cases to a tagged Bats file for changes to
input selection, diagnostics or exit status.

## Parsing decisions

- The CLI checks the message structure even with a custom rules file. Explicit
  levels on empty-field rules still control their diagnostics.
- Types and ordinary footer tokens accept Unicode word characters and
  hyphen-separated words. The subject uses a colon and one ASCII space.
- After the subject, the first paragraph beginning with a valid trailer starts
  the footer section. A colon inside free-form text does not by itself make a
  footer. A malformed ordinary token can be prose, so use `footers-empty` if
  trailers are mandatory. Breaking-change markers have dedicated diagnostics.
- `parser::parse` and `Message::parsed` return ordered, borrowed footers.
  The separator includes the hash in `Refs #42`. The compatibility map joins
  repeated values with newlines and stores the two breaking aliases under
  `BREAKING CHANGE`. An explicit breaking footer takes precedence over the
  subject description when both are present.
- Length rules count Unicode scalar values, including internal line breaks.
  The maximum is inclusive. The owned API normalizes CRLF to LF.

## Performance checks

Compare release builds on the same machine with the same config and a fixed
commit range. Check that both runs validate the same messages before comparing
times. Measure single-message startup separately from range throughput. Keep
timing thresholds out of shared CI runners because process launch times vary.
