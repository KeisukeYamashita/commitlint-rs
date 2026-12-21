use crate::{
    config::Config,
    git::{parse_commit_message, parse_subject},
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

pub(crate) struct Fields<'a> {
    pub subject: Option<&'a str>,
    pub r#type: Option<&'a str>,
    pub scope: Option<&'a str>,
    pub description: Option<&'a str>,
    pub body: Option<&'a str>,
    pub has_footers: bool,
}

impl<'a> From<&'a Message> for Fields<'a> {
    fn from(message: &'a Message) -> Self {
        Self {
            subject: message.subject.as_deref(),
            r#type: message.r#type.as_deref(),
            scope: message.scope.as_deref(),
            description: message.description.as_deref(),
            body: message.body.as_deref(),
            has_footers: message.footers.as_ref().is_some_and(|map| !map.is_empty()),
        }
    }
}

pub fn validate_raw(raw: String, config: &Config) -> Result<LintResult, Error> {
    Ok(validate_str(&raw, config))
}

/// `git rebase --autosquash` folds these commits into the commit they target.
fn is_autosquash(raw: &str) -> bool {
    ["fixup! ", "squash! ", "amend! "]
        .iter()
        .any(|prefix| raw.starts_with(prefix))
}

pub fn validate_str(raw: &str, config: &Config) -> LintResult {
    if config.default_ignores && is_autosquash(raw) {
        return LintResult {
            violations: Vec::new(),
        };
    }
    let rules = &config.rules;
    let violations = match parser::parse_fields(raw, false) {
        Ok(_) if !rules.needs_fields() => Vec::new(),
        Ok((commit, has_footers)) => rules.validate_checked(
            &Fields {
                subject: Some(commit.subject),
                r#type: Some(commit.kind),
                scope: commit.scope,
                description: Some(commit.description),
                body: commit.body,
                has_footers,
            },
            None,
        ),
        Err(error) => {
            let message = Message::new(raw.to_owned());
            rules.validate_checked(&Fields::from(&message), Some(error))
        }
    };
    LintResult { violations }
}

pub fn validate(msg: &Message, config: &Config) -> Result<LintResult, Error> {
    let violations = if config.default_ignores && is_autosquash(&msg.raw) {
        Vec::new()
    } else {
        config.rules.validate(msg)
    };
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
