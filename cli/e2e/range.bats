setup() {
    repo="$BATS_TEST_TMPDIR/repo"
    export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
    git init -q "$repo"
    git -C "$repo" config user.name "Test"
    git -C "$repo" config user.email "test@example.org"
    git -C "$repo" commit -q --allow-empty -m "base: excluded"
}

# bats test_tags=cli
@test "range checks every commit in order even with non-terminal stdin" {
    git -C "$repo" commit -q --allow-empty -m "feat: first" -m "commit 0123456789012345678901234567890123456789"
    git -C "$repo" commit -q --allow-empty -m "fix: second"
    git -C "$repo" commit -q --allow-empty -m "docs: excluded"
    config="$BATS_TEST_TMPDIR/rules.json"
    echo '{"rules":{"type":{"level":"warning","options":["chore"]}}}' > "$config"

    run commitlint --cwd "$repo" --config "$config" --from HEAD~3 --to HEAD~1 </dev/null
    [ "$status" -eq 0 ]
    [ "${#lines[@]}" -eq 2 ]
    [[ "${lines[0]}" == "type feat is not allowed."* ]]
    [[ "${lines[1]}" == "type fix is not allowed."* ]]
}

# bats test_tags=cli
@test "range reports errors after a valid first commit and continues linting" {
    git -C "$repo" commit -q --allow-empty -m "feat: valid"
    git -C "$repo" commit -q --allow-empty -m "invalid"
    git -C "$repo" commit -q --allow-empty -m "fix:"

    run commitlint -d "$repo" -f HEAD~3 </dev/null
    [ "$status" -eq 1 ]
    [ "${#lines[@]}" -eq 2 ]
    [ "${lines[0]}" = "type is empty" ]
    [[ "${lines[1]}" == "description is empty"* ]]
}

# bats test_tags=cli
@test "an empty range succeeds but an empty commit message fails" {
    git -C "$repo" commit -q --allow-empty --allow-empty-message -m ""
    run commitlint -d "$repo" -f HEAD </dev/null
    [ "$status" -eq 0 ]
    [ -z "$output" ]

    run commitlint -d "$repo" -f HEAD~1 </dev/null
    [ "$status" -eq 1 ]
    [[ "$output" == *"type is empty"* ]]
}

# bats test_tags=cli
@test "a bad revision fails even when no lint rules are enabled" {
    config="$BATS_TEST_TMPDIR/rules.json"
    echo '{"rules":{}}' > "$config"
    run commitlint -d "$repo" -f missing-ref -g "$config" </dev/null
    [ "$status" -eq 1 ]
    [[ "$output" == *"git log failed"* ]]
}

# bats test_tags=cli
@test "to alone starts at HEAD and excludes merge commits" {
    git -C "$repo" branch base
    git -C "$repo" checkout -qb topic
    git -C "$repo" commit -q --allow-empty -m "feat: change" -m "Body"
    git -C "$repo" checkout -qb result base
    git -C "$repo" merge -q --no-ff -m "merge without body" topic
    git -C "$repo" checkout -q base
    config="$BATS_TEST_TMPDIR/rules.json"
    echo '{"rules":{"body-empty":{},"type":{"level":"warning","options":["fix"]}}}' > "$config"
    run commitlint -d "$repo" --to result -g "$config" </dev/null
    [ "$status" -eq 0 ]
    [ "${#lines[@]}" -eq 1 ]
    [[ "${lines[0]}" == "type feat is not allowed."* ]]
}

# bats test_tags=cli
@test "an explicit edit file still takes precedence over a range" {
    echo "fix: from the hook" > "$repo/message"
    run commitlint --edit "$repo/message" -d "$repo" --from missing-ref </dev/null
    [ "$status" -eq 0 ]
    [ -z "$output" ]
}

# bats test_tags=cli
@test "each commit in a range gets independent syntax and footer checks" {
    git -C "$repo" commit -q --allow-empty -m "feat!: change" -m "BREAKING CHANGE: migrate"
    git -C "$repo" commit -q --allow-empty -m "feat:missing space"
    git -C "$repo" commit -q --allow-empty -m "fix: no footer"
    git -C "$repo" commit -q --allow-empty -m "docs: link" -m "Refs #42"
    config="$BATS_TEST_TMPDIR/rules.json"
    echo '{"rules":{"footers-empty":{}}}' > "$config"
    run commitlint -d "$repo" -f HEAD~4 -g "$config" </dev/null
    [ "$status" -eq 1 ]
    [ "${#lines[@]}" -eq 2 ]
    [[ "${lines[0]}" == *"expected ': '"* ]]
    [ "${lines[1]}" = "footers are empty" ]
}
