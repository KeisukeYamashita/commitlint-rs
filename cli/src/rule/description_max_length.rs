use super::{Check, Level, Rule};
use crate::{message::Fields, result::Violation};
use serde::{Deserialize, Serialize};

/// DescriptionMaxLength represents the description-max-length rule.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct DescriptionMaxLength {
    /// Level represents the level of the rule.
    level: Option<Level>,

    /// Length represents the maximum length of the description.
    length: usize,
}

impl Check for DescriptionMaxLength {
    const KEY: &'static str = "description-max-length";

    fn diagnostic(&self, _fields: &Fields<'_>) -> String {
        format!("description is longer than {} characters", self.length)
    }

    fn check(&self, fields: &Fields<'_>) -> Option<Violation> {
        fields
            .description
            .is_some_and(|s| s.len() > self.length && s.chars().nth(self.length).is_some())
            .then(|| Violation {
                level: self.level.unwrap_or(Self::LEVEL),
                message: self.diagnostic(fields),
            })
    }
}

impl Default for DescriptionMaxLength {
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
    fn test_long_description() {
        let rule = DescriptionMaxLength {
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
    fn test_empty_description() {
        let rule = DescriptionMaxLength {
            length: 10,
            ..Default::default()
        };
        let message = Message {
            body: None,
            description: None,
            footers: None,
            r#type: Some("feat".to_string()),
            raw: "feat(scope)".to_string(),
            scope: Some("scope".to_string()),
            subject: None,
        };

        assert!(rule.validate(&message).is_none());
    }

    #[test]
    fn test_short_description() {
        let rule = DescriptionMaxLength {
            length: 10,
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
            format!("description is longer than {} characters", rule.length)
        );
    }
}
