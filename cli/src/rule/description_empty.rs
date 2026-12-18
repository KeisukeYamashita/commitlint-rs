use super::{Check, Level, Rule};
use crate::{message::Fields, result::Violation};
use serde::{Deserialize, Serialize};

/// DescriptionEmpty represents the subject-empty rule.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct DescriptionEmpty {
    /// Level represents the level of the rule.
    level: Option<Level>,
}

impl Check for DescriptionEmpty {
    const KEY: &'static str = "description-empty";

    fn diagnostic(&self, _fields: &Fields<'_>) -> String {
        "description is empty or missing space in the beginning".to_string()
    }

    fn check(&self, fields: &Fields<'_>) -> Option<Violation> {
        fields
            .description
            .is_none_or(|s| s.trim().is_empty())
            .then(|| Violation {
                level: self.level.unwrap_or(Self::LEVEL),
                message: self.diagnostic(fields),
            })
    }
}

impl Default for DescriptionEmpty {
    fn default() -> Self {
        Self {
            level: Some(Self::LEVEL),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::message::Message;

    #[test]
    fn test_non_empty_description() {
        let rule = DescriptionEmpty::default();
        let message = Message {
            body: None,
            description: Some("broadcast $destroy event on scope destruction".to_string()),
            footers: None,
            r#type: Some("feat".to_string()),
            raw: "feat(scope): broadcast $destroy event on scope destruction".to_string(),
            scope: Some("scope".to_string()),
            subject: None,
        };

        assert!(rule.validate(&message).is_none());
    }

    #[test]
    fn test_empty_description() {
        let rule = DescriptionEmpty::default();
        let message = Message {
            body: None,
            description: None,
            footers: None,
            r#type: Some("feat".to_string()),
            raw: "(scope):".to_string(),
            scope: Some("scope".to_string()),
            subject: None,
        };

        let violation = rule.validate(&message);
        assert!(violation.is_some());
        assert_eq!(violation.clone().unwrap().level, Level::Error);
        assert_eq!(
            violation.unwrap().message,
            "description is empty or missing space in the beginning".to_string()
        );
    }

    #[test]
    fn test_blank_description() {
        let rule = DescriptionEmpty::default();
        let message = Message {
            body: None,
            description: Some("".to_string()),
            footers: None,
            r#type: Some("feat".to_string()),
            raw: "(scope):".to_string(),
            scope: Some("scope".to_string()),
            subject: None,
        };

        let violation = rule.validate(&message);
        assert!(violation.is_some());
        assert_eq!(violation.clone().unwrap().level, Level::Error);
        assert_eq!(
            violation.unwrap().message,
            "description is empty or missing space in the beginning".to_string()
        );
    }
}
