use crate::{message::Message, result::Violation, rule::Rule};
use serde::{Deserialize, Serialize};

use super::{Format, Level};

/// TypeFormat represents the type-format rule.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct TypeFormat {
    /// Level represents the level of the rule.
    ///
    // Note that currently the default literal is not supported.
    // See: https://github.com/serde-rs/serde/issues/368
    level: Option<Level>,

    /// Format represents the format of the type.
    format: Option<Format>,
}

/// TypeFormat represents the type-format rule.
impl Rule for TypeFormat {
    const NAME: &'static str = "type-format";
    const LEVEL: Level = Level::Error;

    fn message(&self, _message: &Message) -> String {
        self.format.as_ref().unwrap().mismatch("type")
    }

    fn validate(&self, message: &Message) -> Option<Violation> {
        self.format.as_ref()?.validate(
            "type",
            message.r#type.as_deref(),
            self.level.unwrap_or(Self::LEVEL),
        )
    }
}

/// Default implementation of TypeFormat.
impl Default for TypeFormat {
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
        let rule: TypeFormat = serde_json::from_str(r#"{"format":"^[a-z].*"}"#).unwrap();

        let message = Message {
            body: None,
            description: Some("Add new flag".to_string()),
            footers: None,
            r#type: Some("feat".to_string()),
            raw: "feat(scope): Add new flag".to_string(),
            scope: Some("scope".to_string()),
            subject: None,
        };

        assert!(rule.validate(&message).is_none());
    }

    #[test]
    fn test_valid_description_format() {
        let rule: TypeFormat = serde_json::from_str(r#"{"format":"^[a-z].*"}"#).unwrap();

        let message = Message {
            body: None,
            description: Some("Add new flag".to_string()),
            footers: None,
            r#type: Some("Feat".to_string()),
            raw: "Feat(scope): Add new flag".to_string(),
            scope: Some("Scope".to_string()),
            subject: None,
        };

        let violation = rule.validate(&message);
        assert!(violation.is_some());
        assert_eq!(violation.clone().unwrap().level, Level::Error);
        assert_eq!(
            violation.unwrap().message,
            "type format does not match format: ^[a-z].*".to_string()
        );
    }

    #[test]
    fn test_invalid_regex() {
        let rule: TypeFormat = serde_json::from_str(r#"{"format":"("}"#).unwrap();

        let message = Message {
            body: None,
            description: Some("Invalid regex".to_string()),
            footers: None,
            r#type: Some("feat".to_string()),
            raw: "feat(scope): Invalid regex".to_string(),
            scope: Some("scope".to_string()),
            subject: None,
        };

        let violation = rule.validate(&message);
        assert!(violation.is_some());
        assert_eq!(violation.clone().unwrap().level, Level::Error);
        assert!(violation.unwrap().message.contains("regex parse error"));
    }
}
