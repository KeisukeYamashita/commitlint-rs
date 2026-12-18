use crate::{
    config::Config,
    git::{parse_commit_message, parse_subject},
    result::Result as LintResult,
};
use std::{collections::HashMap, fmt::Error};

/// Message represents a single commit message.
///
///
/// ```code
/// <type>[optional scope]: <description>
///
/// [optional body]
///
/// [optional footer(s)]
/// ```
///
#[derive(Clone, Debug)]
pub struct Message {
    /// Body part of the commit message.
    pub body: Option<String>,

    /// Description part of the commit message.
    pub description: Option<String>,
    /// Footers part of the commit message.
    pub footers: Option<HashMap<String, String>>,

    /// Raw commit message (or any input from stdin) including the body and footers.
    pub raw: String,

    /// Type part of the commit message.
    pub r#type: Option<String>,

    /// Scope part of the commit message.
    pub scope: Option<String>,

    /// Subject part of the commit message.
    pub subject: Option<String>,
}

/// Message represents a commit message.
impl Message {
    /// Create a new Message.
    pub fn new(raw: String) -> Self {
        Self::parse(raw, true)
    }

    fn parse(raw: String, include_body: bool) -> Self {
        let (subject, body, footers) = if include_body {
            parse_commit_message(&raw)
        } else {
            let subject = raw.lines().next().unwrap_or_default().trim();
            (subject.to_owned(), None, None)
        };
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
}

/// Parse only the fields needed by the configured rules and validate the message.
pub fn validate_raw(raw: String, config: &Config) -> Result<LintResult, Error> {
    let rules = &config.rules;
    let include_body = rules.body_empty.is_some()
        || rules.body_max_length.is_some()
        || rules.footers_empty.is_some();
    validate(&Message::parse(raw, include_body), config)
}

/// Validate an already parsed commit message.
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
