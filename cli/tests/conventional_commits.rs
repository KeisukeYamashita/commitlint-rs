use commitlint_rs::{
    config::Config,
    message::{Message, validate, validate_raw, validate_str},
    parser::{SyntaxError, parse},
    rule::Level,
};

fn check(raw: &str, config: &Config) -> Vec<(Level, String)> {
    let fast = validate_raw(raw.to_owned(), config).unwrap();
    let owned = validate(&Message::new(raw.to_owned()), config).unwrap();
    let summarize = |result: commitlint_rs::result::Result| {
        result
            .violations
            .into_iter()
            .map(|v| (v.level, v.message))
            .collect::<Vec<_>>()
    };
    let fast = summarize(fast);
    assert_eq!(fast, summarize(validate_str(raw, config)), "{raw:?}");
    assert_eq!(
        fast,
        summarize(owned),
        "validation paths disagree for {raw:?}"
    );
    fast
}

fn valid(raw: &str) {
    assert!(parse(raw).is_ok(), "{raw:?}");
    assert_eq!(check(raw, &Config::default()), [], "{raw:?}");
}

#[test]
fn examples() {
    let cases = [
        (
            "feat: extend config\n\nBREAKING CHANGE: new defaults",
            "feat",
            None,
            false,
            "extend config",
            None,
            Some("new defaults"),
            1,
        ),
        (
            "feat!: retire endpoint",
            "feat",
            None,
            true,
            "retire endpoint",
            None,
            Some("retire endpoint"),
            0,
        ),
        (
            "feat(api)!: retire endpoint",
            "feat",
            Some("api"),
            true,
            "retire endpoint",
            None,
            Some("retire endpoint"),
            0,
        ),
        (
            "feat!: remove adapter\n\nBREAKING CHANGE: use v2",
            "feat",
            None,
            true,
            "remove adapter",
            None,
            Some("use v2"),
            1,
        ),
        (
            "docs: add examples",
            "docs",
            None,
            false,
            "add examples",
            None,
            None,
            0,
        ),
        (
            "feat(lang): support Japanese",
            "feat",
            Some("lang"),
            false,
            "support Japanese",
            None,
            None,
            0,
        ),
        (
            "fix: serialize writes\n\nUse a lock.\nKeep order.\n\nRetry on conflicts.\n\nReviewed-by: A\nRefs: #7",
            "fix",
            None,
            false,
            "serialize writes",
            Some("Use a lock.\nKeep order.\n\nRetry on conflicts."),
            None,
            2,
        ),
    ];
    for (raw, kind, scope, bang, description, body, breaking, count) in cases {
        valid(raw);
        let parsed = parse(raw).unwrap();
        assert_eq!(
            (parsed.kind, parsed.scope, parsed.bang, parsed.description),
            (kind, scope, bang, description)
        );
        assert_eq!(parsed.body, body);
        assert_eq!(parsed.footers.len(), count);
        assert_eq!(parsed.breaking_change(), breaking);
        assert_eq!(parsed.is_breaking(), breaking.is_some());
        let owned = Message::new(raw.to_owned());
        assert_eq!(owned.parsed().unwrap(), parsed);
        assert_eq!(owned.is_breaking(), breaking.is_some());
        assert_eq!(owned.body.as_deref(), body);
    }
}

#[test]
fn combinations_of_headers_bodies_footers_and_line_endings() {
    for kind in [
        "feat", "FIX", "Custom", "bug-fix", "修正", "e\u{301}", "a_1",
    ] {
        for scope in ["", "(cli)", "(@org/ui)", "(a:b)", "(日本語)"] {
            for bang in ["", "!"] {
                for body in ["", "\n\none", "\n\none\n\n  two"] {
                    for footer in ["", "\n\nRefs #12", "\n\nBREAKING-CHANGE: migrate"] {
                        let raw = format!("{kind}{scope}{bang}: 説明: details!{body}{footer}");
                        for message in [
                            raw.clone(),
                            format!("{raw}\n"),
                            format!("{}\r\n", raw.replace('\n', "\r\n")),
                        ] {
                            valid(&message);
                            let parsed = parse(&message).unwrap();
                            assert_eq!(parsed.kind, kind);
                            assert_eq!(
                                parsed.scope,
                                scope.strip_prefix('(').and_then(|s| s.strip_suffix(')'))
                            );
                            assert_eq!(parsed.bang, !bang.is_empty());
                            assert_eq!(parsed.description, "説明: details!");
                            assert_eq!(
                                parsed.body.map(|s| s.replace("\r\n", "\n")),
                                body.strip_prefix("\n\n").map(String::from)
                            );
                            assert_eq!(parsed.footers.len(), usize::from(!footer.is_empty()));
                            assert_eq!(
                                parsed.is_breaking(),
                                !bang.is_empty() || footer.contains("BREAKING")
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn syntax_violations_are_rejected_even_with_custom_rules() {
    use SyntaxError::*;
    let custom: Config =
        serde_json::from_str(r#"{"rules":{"description-max-length":{"length":72}}}"#).unwrap();
    for (error, inputs) in [
        (EmptySubject, &["", " ", "\n", "\r\nfix: later"][..]),
        (
            MissingType,
            &[": description", "(cli): title", "!: title", "invalid"],
        ),
        (
            InvalidType,
            &[
                " fix: title",
                "fix : title",
                "foo bar: title",
                "-fix: title",
                "fix-: title",
                "🚀: title",
            ],
        ),
        (
            InvalidScope,
            &[
                "fix(): title",
                "fix( ): title",
                "fix(\t): title",
                "fix( api): title",
                "fix(api: title",
                "fix((x)): title",
            ],
        ),
        (
            InvalidSeparator,
            &[
                "fix:no space",
                "fix:\tbad",
                "fix:\u{3000}bad",
                "fix:  bad",
                "fix!:bad",
                "fix!!: bad",
                "fix!(api): bad",
                "fix(api)!!: bad",
                "fix(api) : bad",
                "fix(api) bad",
            ],
        ),
        (
            EmptyDescription,
            &[
                "fix:",
                "fix: ",
                "fix:    ",
                "fix(cli)!: \r\n",
                "fix: \n\nbody",
            ],
        ),
        (
            MissingBlankLine,
            &[
                "fix: title\nbody",
                "fix: title\r\nRefs: 12",
                "fix: title\nBREAKING CHANGE: API",
            ],
        ),
        (
            MissingFooterSeparator,
            &[
                "fix: title\n\nbody\nBREAKING CHANGE: migrate",
                "fix: title\r\n\r\nbody\r\nBREAKING-CHANGE: migrate",
            ],
        ),
        (
            InvalidBreakingChange,
            &[
                "feat: x\n\nbreaking change: wrong case",
                "feat: x\n\nBreaking-Change: wrong case",
                "feat: x\n\nBREAKING CHANGE:no space",
                "feat: x\n\nBREAKING CHANGE : extra space",
                "feat: x\n\nBREAKING-CHANGE:\tmissing space",
                "fix: x\n\nBREAKING-CHANGE #1",
                "feat: x\n\nBREAKING CHANGE:",
                "feat!: x\n\nBREAKING-CHANGE:   ",
                "feat: x\n\nbody\n\nRefs: 12\nbreaking CHANGE: bad",
                "feat: x\n\nBREAKING CHANGE: \nRefs: #1",
            ],
        ),
        (
            EmptyFooter,
            &[
                "fix: x\n\nRefs #",
                "fix: x\n\nRefs: ",
                "fix: x\n\nRefs:  \nNext: x",
            ],
        ),
    ] {
        for raw in inputs {
            assert_eq!(parse(raw).unwrap_err(), error, "{raw:?}");
            for config in [&Config::default(), &custom] {
                assert!(
                    check(raw, config)
                        .iter()
                        .any(|(level, _)| *level == Level::Error),
                    "{raw:?}"
                );
            }
        }
    }
}

#[test]
fn ordered_repeated_footers_and_continuations() {
    let raw = "fix: repair\n\nbody\n\nReviewed-by: Alice\n  team A\n\ncontinued\nRefs #12\nReviewed-by: Bob\nrefs: #34\nLink: https://example.org:8000/a\n";
    valid(raw);
    let c = parse(raw).unwrap();
    assert_eq!(c.body, Some("body"));
    assert_eq!(
        c.footers
            .iter()
            .map(|f| (f.token, f.separator, f.value))
            .collect::<Vec<_>>(),
        [
            ("Reviewed-by", ": ", "Alice\n  team A\n\ncontinued"),
            ("Refs", " #", "12"),
            ("Reviewed-by", ": ", "Bob"),
            ("refs", ": ", "#34"),
            ("Link", ": ", "https://example.org:8000/a"),
        ]
    );
    assert_eq!(c.footer_values("REFS").collect::<Vec<_>>(), ["12", "#34"]);
    assert_eq!(
        c.footer_values("reviewed-BY").collect::<Vec<_>>(),
        ["Alice\n  team A\n\ncontinued", "Bob"]
    );
    let map = Message::new(raw.to_owned()).footers.unwrap();
    assert_eq!(map["Reviewed-by"], "Alice\n  team A\n\ncontinued\nBob");
}

#[test]
fn breaking_forms_are_equivalent_and_keep_multiline_values() {
    for token in ["BREAKING CHANGE", "BREAKING-CHANGE"] {
        for prefix in ["docs", "fix(api)", "chore!", "custom(api)!"] {
            let raw = format!("{prefix}: migrate\n\n{token}: replace API\nkeep backups\nRefs #7");
            valid(&raw);
            let c = parse(&raw).unwrap();
            let value = "replace API\nkeep backups";
            assert_eq!(c.breaking_change(), Some(value));
            for key in ["BREAKING CHANGE", "BREAKING-CHANGE"] {
                assert_eq!(c.footer_values(key).collect::<Vec<_>>(), [value]);
            }
            assert_eq!(c.footer_values("breaking change").count(), 0);
            assert_eq!(Message::new(raw).footers.unwrap()["BREAKING CHANGE"], value);
        }
    }
}

#[test]
fn free_form_body_is_preserved() {
    for body in [
        "line one\nRefs: still body",
        "http://example.org\n\n  indented: code\n\nthird\n\nfourth",
        "This is prose: keep it.\n\nReviewed by: not a token\n\nKey:without-space",
        "Do not mark BREAKING CHANGE: in prose.\n\nA!\n\n# markdown",
        "    fn foo() {\n        let n = 1;\n    }",
    ] {
        let raw = format!("docs: examples!\n\n{body}\n");
        valid(&raw);
        let c = parse(&raw).unwrap();
        assert_eq!(c.body, Some(body));
        assert!(c.footers.is_empty());
        assert!(!c.is_breaking());
    }
}

#[test]
fn long_body_fast_path_preserves_boundaries_and_checks_every_trailer() {
    for size in [4095, 4096, 4097] {
        let text = "a".repeat(size);
        for body in [text.clone(), format!("  {text}"), format!("{text}  ")] {
            let raw = format!("fix: long body\r\n\r\n{body}\r\n");
            valid(&raw);
            assert_eq!(parse(&raw).unwrap().body, Some(body.as_str()));
        }
        let prefix = format!("fix: long body\n\n{text}\n\n");
        for trailer in ["Refs #42", "Refs: 42"] {
            let raw = format!("{prefix}{trailer}");
            let commit = parse(&raw).unwrap();
            assert_eq!(commit.body, Some(text.as_str()));
            assert_eq!(commit.footer_values("refs").collect::<Vec<_>>(), ["42"]);
            assert!(configured(&raw, r#""footers-empty":{}"#).is_empty());
        }
        for marker in ["BREAKING CHANGE", "breaking-change"] {
            let raw = format!("{prefix}{marker}");
            assert_eq!(parse(&raw).unwrap_err(), SyntaxError::InvalidBreakingChange);
            assert_eq!(check(&raw, &Config::default())[0].0, Level::Error);
        }
    }
}

#[test]
fn large_messages_keep_the_same_grammar() {
    let body = "a paragraph.\n".repeat(8192);
    let raw = format!("feat: large\n\n{body}");
    assert_eq!(parse(&raw).unwrap().body, Some(body.trim_end()));
    let with_footer = format!("{raw}\nBREAKING CHANGE: migrate");
    assert_eq!(
        parse(&with_footer).unwrap().breaking_change(),
        Some("migrate")
    );
    let invalid = format!("{raw}\nBREAKING CHANGE:");
    assert_eq!(
        parse(&invalid).unwrap_err(),
        SyntaxError::InvalidBreakingChange
    );
    assert_eq!(check(&invalid, &Config::default())[0].0, Level::Error);
}

fn configured(raw: &str, rules: &str) -> Vec<(Level, String)> {
    let config = serde_json::from_str(&format!(r#"{{"rules":{{{rules}}}}}"#)).unwrap();
    check(raw, &config)
}

#[test]
fn borrowed_checks_count_crlf_once_and_preserve_violation_order() {
    let rules = r#""body-max-length":{"length":3},"description-max-length":{"length":1},"footers-empty":{}"#;
    for newline in ["\n", "\r\n"] {
        let raw = "fix: ok\n\n一\n🌏a".replace('\n', newline);
        let result = configured(&raw, rules);
        assert_eq!(
            result
                .iter()
                .map(|(_, text)| text.as_str())
                .collect::<Vec<_>>(),
            [
                "body is longer than 3 characters",
                "description is longer than 1 characters",
                "footers are empty"
            ]
        );
        let raw = "fix: x\n\n一\n🌏\n\nRefs #1\nRefs #2".replace('\n', newline);
        assert!(configured(&raw, rules).is_empty());
    }
}

#[test]
fn required_fields_and_optional_sections_honor_configured_levels() {
    for (rule, bad, good, expected) in [
        ("subject-empty", "   ", "feat: ok", "subject is empty"),
        ("type-empty", "invalid", "fix: valid", "type is empty"),
        (
            "description-empty",
            "fix: ",
            "fix: title",
            "description is empty",
        ),
        (
            "scope-empty",
            "ci: checks",
            "ci(web): checks",
            "scope is empty",
        ),
        (
            "body-empty",
            "feat: x\n\nBREAKING CHANGE: details",
            "feat: x\n\nbody",
            "body is empty",
        ),
        (
            "footers-empty",
            "fix: x\n\nplain body",
            "fix: x\n\nRefs #42",
            "footers are empty",
        ),
    ] {
        for (name, level) in [
            ("error", Level::Error),
            ("warning", Level::Warning),
            ("ignore", Level::Ignore),
        ] {
            let rules = format!(r#""{rule}":{{"level":"{name}"}}"#);
            let violations = configured(bad, &rules);
            assert_eq!(violations.len(), 1, "{rule} on {bad:?}");
            assert_eq!(violations[0].0, level);
            assert!(violations[0].1.starts_with(expected));
            assert!(configured(good, &rules).is_empty());
        }
    }
}

#[test]
fn length_limits_are_inclusive_and_count_unicode_scalar_values() {
    for (rule, good, bad, length) in [
        ("type-max-length", "修正: a", "不具合: a", 2),
        ("scope-max-length", "fix(画面): a", "fix(画面名): a", 2),
        ("description-max-length", "docs: a🌏", "docs: a🌏b", 2),
        (
            "body-max-length",
            "fix: a\r\n\r\n一\r\n\r\n二\r\n\r\nRefs: #12",
            "fix: a\n\n一\n\n二三",
            4,
        ),
        (
            "body-max-line-length",
            "fix: a\r\n\r\n一二\r\n三四\r\n\r\nRefs: #12",
            "fix: a\n\n一二\n三四五",
            2,
        ),
    ] {
        let rules = format!(r#""{rule}":{{"length":{length}}}"#);
        assert!(configured(good, &rules).is_empty(), "{rule}");
        assert_eq!(configured(bad, &rules).len(), 1, "{rule}");
    }
}

#[test]
fn options_ignore_case_and_formats_keep_original_spelling() {
    let options = r#""type":{"options":["feat","änderung"]},"scope":{"options":["cli","écran"],"optional":false}"#;
    assert!(configured("FEAT(Cli): x", options).is_empty());
    assert!(configured("ÄNDERUNG(ÉCRAN): x", options).is_empty());
    assert_eq!(configured("fix(web): x", options).len(), 2);
    let formats = r#""type-format":{"format":"^feat$"},"scope-format":{"format":"^cli$"},"description-format":{"format":"^lower$"}"#;
    assert!(configured("feat(cli): lower", formats).is_empty());
    assert_eq!(configured("Feat(CLI): Lower", formats).len(), 3);
}

#[test]
fn footer_like_prose_does_not_satisfy_a_footer_requirement() {
    for tail in [
        "body\nRefs: 1",
        "Refs:missing space",
        "Reviewed by: someone",
        "https://example.com",
        "Refs#7",
    ] {
        let raw = format!("test: title\n\n{tail}");
        let result = configured(&raw, r#""footers-empty":{}"#);
        assert_eq!(
            result,
            [(Level::Error, "footers are empty".to_owned())],
            "{tail:?}"
        );
    }
}

#[test]
fn autosquash_commits_are_not_linted() {
    let rules = r#""type":{"options":["feat"]},"body-empty":{}"#;
    for raw in [
        "fixup! feat: add flag",
        "squash! feat: add flag\n\nmore notes",
        "amend! feat: add flag\n\nfeat: add flags",
        "fixup! fixup! not conventional",
    ] {
        assert_eq!(configured(raw, rules), [], "{raw:?}");
    }
    for raw in ["fixup!: add flag", "fixup feat: add flag", "Fixup! feat: x"] {
        assert_ne!(configured(raw, rules), [], "{raw:?}");
    }

    let strict: Config =
        serde_json::from_str(r#"{"default-ignores":false,"rules":{"type-empty":{}}}"#).unwrap();
    assert_ne!(check("fixup! feat: add flag", &strict), []);
}
