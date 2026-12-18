use super::{Check, Level, Rule};
use crate::{message::Fields, result::Violation};
use serde::{Deserialize, Serialize};

/// ScopeMaxLength represents the description-max-length rule.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct ScopeMaxLength {
    /// Level represents the level of the rule.
    level: Option<Level>,

    /// Length represents the maximum length of the scope.
    length: usize,
}

impl Check for ScopeMaxLength {
    const KEY: &'static str = "scope-max-length";

    fn diagnostic(&self, _fields: &Fields<'_>) -> String {
        format!("scope is longer than {} characters", self.length)
    }

    fn check(&self, fields: &Fields<'_>) -> Option<Violation> {
        fields
            .scope
            .is_some_and(|s| s.len() > self.length && s.chars().nth(self.length).is_some())
            .then(|| Violation {
                level: self.level.unwrap_or(Self::LEVEL),
                message: self.diagnostic(fields),
            })
    }
}

impl Default for ScopeMaxLength {
    fn default() -> Self {
        Self {
            level: Some(Self::LEVEL),
            length: 72,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::message::Message;

    #[test]
    fn test_long_scope() {
        let rule = ScopeMaxLength {
            length: usize::MAX,
            ..Default::default()
        };
        let message = Message {
            body: None,
            description: Some("desc".to_string()),
            footers: None,
            r#type: Some("feat".to_string()),
            raw: "feat(scope): desc".to_string(),
            scope: Some("scope".to_string()),
            subject: Some("feat(scope): desc".to_string()),
        };

        assert!(rule.validate(&message).is_none());
    }

    #[test]
    fn test_no_scope() {
        let rule = ScopeMaxLength {
            length: usize::MAX,
            ..Default::default()
        };
        let message = Message {
            body: None,
            description: Some("desc".to_string()),
            footers: None,
            r#type: Some("feat".to_string()),
            raw: "feat(scope): desc".to_string(),
            scope: None,
            subject: Some("feat(scope): desc".to_string()),
        };

        assert!(rule.validate(&message).is_none());
    }

    #[test]
    fn test_short_scope() {
        let rule = ScopeMaxLength {
            length: 3,
            ..Default::default()
        };
        let message = Message {
            body: None,
            description: Some("feat(scope): I'm long description".to_string()),
            footers: None,
            r#type: Some("feat".to_string()),
            raw: "feat(scope): I'm long description".to_string(),
            scope: Some("scope".to_string()),
            subject: None,
        };

        let violation = rule.validate(&message);
        assert!(violation.is_some());
        assert_eq!(violation.clone().unwrap().level, Level::Error);
        assert_eq!(
            violation.unwrap().message,
            format!("scope is longer than {} characters", rule.length)
        );
    }
}
