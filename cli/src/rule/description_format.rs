use crate::{message::Message, result::Violation, rule::Rule};
use serde::{Deserialize, Serialize};

use super::{Format, Level};

/// DescriptionFormat represents the description-format rule.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct DescriptionFormat {
    /// Level represents the level of the rule.
    ///
    // Note that currently the default literal is not supported.
    // See: https://github.com/serde-rs/serde/issues/368
    level: Option<Level>,

    /// Format represents the format of the description.
    format: Option<Format>,
}

/// DescriptionFormat represents the description-format rule.
impl Rule for DescriptionFormat {
    const NAME: &'static str = "description-format";
    const LEVEL: Level = Level::Error;

    fn message(&self, _message: &Message) -> String {
        self.format.as_ref().unwrap().mismatch("description")
    }

    fn validate(&self, message: &Message) -> Option<Violation> {
        self.format.as_ref()?.validate(
            "description",
            message.description.as_deref(),
            self.level.unwrap_or(Self::LEVEL),
        )
    }
}

/// Default implementation of DescriptionFormat.
impl Default for DescriptionFormat {
    fn default() -> Self {
        Self {
            level: Some(Self::LEVEL),
            format: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_invalid_description_format() {
        let rule: DescriptionFormat = serde_json::from_str(r#"{"format":"^[a-z].*"}"#).unwrap();

        let message = Message {
            body: None,
            description: Some("add new flag".to_string()),
            footers: None,
            r#type: Some("feat".to_string()),
            raw: "feat(scope): add new flag".to_string(),
            scope: Some("scope".to_string()),
            subject: None,
        };

        assert!(rule.validate(&message).is_none());
    }

    #[test]
    fn test_valid_description_format() {
        let rule: DescriptionFormat = serde_json::from_str(r#"{"format":"^[a-z].*"}"#).unwrap();

        let message = Message {
            body: None,
            description: Some("Add new flag".to_string()),
            footers: None,
            r#type: Some("feat".to_string()),
            raw: "feat(scope): Add new flag".to_string(),
            scope: Some("scope".to_string()),
            subject: None,
        };

        let violation = rule.validate(&message);
        assert!(violation.is_some());
        assert_eq!(violation.clone().unwrap().level, Level::Error);
        assert_eq!(
            violation.unwrap().message,
            "description format does not match format: ^[a-z].*".to_string()
        );
    }

    #[test]
    fn test_invalid_regex() {
        let rule: DescriptionFormat = serde_json::from_str(r#"{"format":"("}"#).unwrap();

        let message = Message {
            body: None,
            description: Some("Add regex".to_string()),
            footers: None,
            r#type: Some("feat".to_string()),
            raw: "feat(scope): Add regex".to_string(),
            scope: Some("scope".to_string()),
            subject: None,
        };

        let violation = rule.validate(&message);
        assert!(violation.is_some());
        assert_eq!(violation.clone().unwrap().level, Level::Error);
        assert!(violation.unwrap().message.contains("regex parse error"));
    }
}
