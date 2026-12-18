use crate::{
    config::Config,
    git::{footer_map, normalize_lines, parse_commit_message, parse_subject},
    parser::{self, Commit},
    result::Result as LintResult,
};
use std::{collections::HashMap, fmt::Error};

#[derive(Clone, Debug)]
pub struct Message {
    pub body: Option<String>,
    pub description: Option<String>,
    /// Repeated values are joined with newlines. [Message::parsed] keeps them separate.
    pub footers: Option<HashMap<String, String>>,
    pub raw: String,
    pub r#type: Option<String>,
    pub scope: Option<String>,
    pub subject: Option<String>,
}

impl Message {
    pub fn new(raw: String) -> Self {
        let (subject, body, footers) = parse_commit_message(&raw);
        let (r#type, scope, description) = parse_subject(&subject);
        Self {
            body,
            description,
            footers,
            raw,
            r#type,
            scope,
            subject: Some(subject),
        }
    }

    /// Reparse the original input with strict syntax checks.
    pub fn parsed(&self) -> Result<Commit<'_>, parser::SyntaxError> {
        parser::parse(&self.raw)
    }

    pub fn is_breaking(&self) -> bool {
        self.parsed().is_ok_and(|commit| commit.is_breaking())
    }
}

pub fn validate_raw(raw: String, config: &Config) -> Result<LintResult, Error> {
    let rules = &config.rules;
    let parsed = match parser::parse_fields(&raw, rules.footers_empty.is_some()) {
        Ok(parsed) => parsed,
        Err(error) => {
            let violations = rules.validate_checked(&Message::new(raw), Some(error));
            return Ok(LintResult { violations });
        }
    };
    if !rules.needs_fields() {
        return Ok(LintResult {
            violations: Vec::new(),
        });
    }
    let message = Message {
        body: if rules.body_empty.is_some() || rules.body_max_length.is_some() {
            parsed.body.map(normalize_lines)
        } else {
            None
        },
        footers: if rules.footers_empty.is_some() {
            footer_map(&parsed.footers)
        } else {
            None
        },
        description: Some(parsed.description.to_owned()),
        r#type: Some(parsed.kind.to_owned()),
        scope: parsed.scope.map(str::to_owned),
        subject: Some(parsed.subject.to_owned()),
        raw,
    };
    Ok(LintResult {
        violations: rules.validate_checked(&message, None),
    })
}

pub fn validate(msg: &Message, config: &Config) -> Result<LintResult, Error> {
    let violations = config.rules.validate(msg);
    Ok(LintResult { violations })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_validation_respects_body_rules() {
        let config: Config =
            serde_json::from_str(r#"{"rules":{"body-empty":{},"body-max-length":{"length":5}}}"#)
                .unwrap();
        for (input, expected) in [
            ("feat: test", Some("body is empty")),
            ("feat: test\n\nbody", None),
            (
                "feat: test\n\nlonger",
                Some("body is longer than 5 characters"),
            ),
        ] {
            let result = validate_raw(input.to_owned(), &config).unwrap();
            assert_eq!(
                result.violations.first().map(|v| v.message.as_str()),
                expected
            );
        }
    }

    #[test]
    fn format_rules_are_reusable_and_keep_their_serialized_form() {
        let config: Config = serde_json::from_str(
            r#"{"rules":{"type-format":{"format":"^\\w+$"},"scope-format":{"format":"("},"description-format":{"format":"^add"}}}"#,
        )
        .unwrap();
        let before = config.to_string();
        for subject in ["修正(cli): add tests", "fix: add another"] {
            let result = validate_raw(subject.to_owned(), &config).unwrap();
            assert_eq!(result.violations.len(), 1);
            assert!(result.violations[0].message.contains("regex parse error"));
        }
        assert_eq!(config.to_string(), before);
    }
}
