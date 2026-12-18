use super::{Check, Format, Level, Rule};
use crate::{message::Fields, result::Violation};
use serde::{Deserialize, Serialize};

/// DescriptionFormat represents the description-format rule.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct DescriptionFormat {
    /// Level represents the level of the rule.
    level: Option<Level>,

    /// Format represents the format of the description.
    format: Option<Format>,
}

impl Check for DescriptionFormat {
    const KEY: &'static str = "description-format";

    fn diagnostic(&self, _fields: &Fields<'_>) -> String {
        self.format.as_ref().unwrap().mismatch("description")
    }

    fn check(&self, fields: &Fields<'_>) -> Option<Violation> {
        self.format.as_ref()?.validate(
            "description",
            fields.description,
            self.level.unwrap_or(Self::LEVEL),
        )
    }
}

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
    use crate::message::Message;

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
