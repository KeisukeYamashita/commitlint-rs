# bats test_tags=cli
@test "stdin enforces separators and accepts both breaking change forms" {
    for message in 'feat:missing space' $'feat:\tbad' 'fix( ): empty' $'feat: title\nbody' $'fix: title\n\nbreaking change: incorrect'; do
        run commitlint <<< "$message"
        [ "$status" -eq 1 ]
        [ -n "$output" ]
    done
    for message in 'fix(cli)!: change format' $'feat: migrate\n\nBREAKING CHANGE: use v2' $'chore!: migrate\n\nBREAKING-CHANGE: use v2'; do
        run commitlint <<< "$message"
        [ "$status" -eq 0 ]
        [ -z "$output" ]
    done
}

# bats test_tags=cli
@test "edit files handle CRLF, paragraphs, hash trailers and case-insensitive options" {
    config="$BATS_TEST_TMPDIR/config.yml"
    message="$BATS_TEST_TMPDIR/message"
    cat > "$config" <<'YAML'
rules:
  type:
    options: [feat]
  scope:
    options: [api]
    optional: false
  body-max-length:
    length: 4
  footers-empty:
    level: error
YAML
    printf 'FEAT(Api)!: title\r\n\r\na\r\n\r\nb\r\n\r\nRefs #42\r\n' > "$message"
    run commitlint --edit "$message" --config "$config"
    [ "$status" -eq 0 ]
    printf 'FEAT(Api)!: title\n\na\n\nbc\n' > "$message"
    run commitlint --edit "$message" --config "$config"
    [ "$status" -eq 1 ]
    [ "${#lines[@]}" -eq 2 ]
    [[ "$output" == *"body is longer"* ]]
    [[ "$output" == *"footers are empty"* ]]
}

# bats test_tags=cli
@test "empty-field warnings and ignored rules do not change the exit status" {
    config="$BATS_TEST_TMPDIR/config.json"
    echo '{"rules":{"footers-empty":{"level":"warning"},"body-empty":{"level":"ignore"}}}' > "$config"
    run commitlint --config "$config" <<< "fix: example"
    [ "$status" -eq 0 ]
    [ "$output" = "footers are empty" ]
}
