use super::{Check, Format, Level, Rule};
use crate::{message::Fields, result::Violation};
use serde::{Deserialize, Serialize};

/// ScopeFormat represents the scope-format rule.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct ScopeFormat {
    /// Level represents the level of the rule.
    level: Option<Level>,

    /// Format represents the format of the scope.
    format: Option<Format>,
}

impl Check for ScopeFormat {
    const KEY: &'static str = "scope-format";

    fn diagnostic(&self, _fields: &Fields<'_>) -> String {
        self.format.as_ref().unwrap().mismatch("scope")
    }

    fn check(&self, fields: &Fields<'_>) -> Option<Violation> {
        // The scope and scope-empty rules decide whether a scope is required.
        self.format.as_ref()?.validate_optional(
            "scope",
            fields.scope,
            self.level.unwrap_or(Self::LEVEL),
        )
    }
}

impl Default for ScopeFormat {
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
        let rule: ScopeFormat = serde_json::from_str(r#"{"format":"^[a-z].*"}"#).unwrap();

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
        let rule: ScopeFormat = serde_json::from_str(r#"{"format":"^[a-z].*"}"#).unwrap();

        let message = Message {
            body: None,
            description: Some("Add new flag".to_string()),
            footers: None,
            r#type: Some("feat".to_string()),
            raw: "feat(Scope): Add new flag".to_string(),
            scope: Some("Scope".to_string()),
            subject: None,
        };

        let violation = rule.validate(&message);
        assert!(violation.is_some());
        assert_eq!(violation.clone().unwrap().level, Level::Error);
        assert_eq!(
            violation.unwrap().message,
            "scope format does not match format: ^[a-z].*".to_string()
        );
    }

    #[test]
    fn test_missing_scope() {
        let rule: ScopeFormat = serde_json::from_str(r#"{"format":"^.+$"}"#).unwrap();

        let message = Message {
            body: None,
            description: Some("add new flag".to_string()),
            footers: None,
            r#type: Some("feat".to_string()),
            raw: "feat: add new flag".to_string(),
            scope: None,
            subject: None,
        };

        assert!(rule.validate(&message).is_none());

        let invalid: ScopeFormat = serde_json::from_str(r#"{"format":"("}"#).unwrap();
        assert!(
            invalid
                .validate(&message)
                .unwrap()
                .message
                .contains("regex parse error")
        );
    }

    #[test]
    fn test_invalid_regex() {
        let rule: ScopeFormat = serde_json::from_str(r#"{"format":"("}"#).unwrap();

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
