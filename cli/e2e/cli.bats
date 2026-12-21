# bats test_tags=cli
@test "not existing config file" {
    run bash -c 'echo "feat(cli): impl -a flag" | commitlint --config not-existing-config.js'
    [ "$status" -eq 1 ]
}

# bats test_tags=cli
@test "extensionless config accepts YAML and JSON and round-trips through print-config" {
    cd "$BATS_TEST_TMPDIR"
    printf 'rules:\n  type:\n    options: [feat]\n' > .commitlintrc
    run commitlint --print-config <<< "feat: ok"
    [ "$status" -eq 0 ]
    printf '%s\n' "$output" > rules.yml
    run commitlint --config rules.yml <<< "fix: rejected"
    [ "$status" -eq 1 ]
    [[ "$output" == *"type fix is not allowed"* ]]
    echo '{"rules":{"type":{"options":["fix"]}}}' > .commitlintrc
    run commitlint <<< "fix: accepted"
    [ "$status" -eq 0 ]
}

# bats test_tags=cli
@test "body-max-line-length checks each line of the body" {
    cd "$BATS_TEST_TMPDIR"
    printf 'rules:\n  body-max-line-length:\n    length: 10\n' > .commitlintrc.yaml
    run commitlint <<< $'feat: add flag\n\nshort line\nshort line'
    [ "$status" -eq 0 ]
    run commitlint <<< $'feat: add flag\n\nshort line\na longer line'
    [ "$status" -eq 1 ]
    [ "$output" = "body has a line longer than 10 characters" ]
}

# bats test_tags=cli
@test "unreadable or malformed configs return a diagnostic without panicking" {
    cd "$BATS_TEST_TMPDIR"
    mkdir dir.yaml
    run commitlint --config dir.yaml <<< "fix: ok"
    [ "$status" -eq 1 ]
    [[ "$output" == *"Failed to read configuration file"* ]]
    for ext in json yaml yml; do
        echo '{' > "bad.$ext"
        run commitlint --config "bad.$ext" <<< "fix: ok"
        [ "$status" -eq 1 ]
        [[ "$output" == *"Failed to parse configuration file"* ]]
    done
}
