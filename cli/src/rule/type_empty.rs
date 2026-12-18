use super::{Check, Level, Rule};
use crate::{message::Fields, result::Violation};
use serde::{Deserialize, Serialize};

/// TypeEmpty represents the type-empty rule.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct TypeEmpty {
    /// Level represents the level of the rule.
    level: Option<Level>,
}

impl Check for TypeEmpty {
    const KEY: &'static str = "type-empty";

    fn diagnostic(&self, _fields: &Fields<'_>) -> String {
        "type is empty".to_string()
    }

    fn check(&self, fields: &Fields<'_>) -> Option<Violation> {
        fields
            .r#type
            .is_none_or(|s| s.trim().is_empty())
            .then(|| Violation {
                level: self.level.unwrap_or(Self::LEVEL),
                message: self.diagnostic(fields),
            })
    }
}

impl Default for TypeEmpty {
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
    fn test_non_empty_type() {
        let rule = TypeEmpty::default();
        let message = Message {
            body: None,
            description: None,
            footers: None,
            r#type: Some("feat".to_string()),
            raw: "feat(scope): broadcast $destroy event on scope destruction".to_string(),
            scope: None,
            subject: None,
        };

        assert!(rule.validate(&message).is_none());
    }

    #[test]
    fn test_empty_type() {
        let rule = TypeEmpty::default();
        let message = Message {
            body: None,
            description: None,
            footers: None,
            r#type: None,
            raw: "(scope): broadcast $destroy event on scope destruction".to_string(),
            scope: None,
            subject: None,
        };

        let violation = rule.validate(&message);
        assert!(violation.is_some());
        assert_eq!(violation.clone().unwrap().level, Level::Error);
        assert_eq!(violation.unwrap().message, "type is empty".to_string());
    }
}
