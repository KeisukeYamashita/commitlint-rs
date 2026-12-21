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

# bats test_tags=cli
@test "edit files ignore comment lines and the verbose diff" {
    cd "$BATS_TEST_TMPDIR"
    printf 'rules:\n  body-empty:\n    level: error\n' > .commitlintrc.yaml
    printf 'feat: add flag\n# Please enter the commit message for your changes.\n#\n# On branch main\n' > message
    run commitlint --edit message
    [ "$status" -eq 1 ]
    [ "$output" = "body is empty" ]
    printf 'feat: add flag\n\nExplain the flag.\n# Please enter the commit message for your changes.\n# ------------------------ >8 ------------------------\n# Do not modify or remove the line above.\ndiff --git a/a b/a\n' > message
    run commitlint --edit message
    [ "$status" -eq 0 ]
    printf 'feat: add flag\n# comment\n' | {
        run commitlint
        [ "$status" -eq 1 ]
        [ "$output" = "expected a blank line after the subject" ]
    }
}
