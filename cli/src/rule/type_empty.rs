use crate::{message::Message, result::Violation, rule::Rule};
use serde::{Deserialize, Serialize};

use super::Level;

/// TypeEmpty represents the type-empty rule.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct TypeEmpty {
    /// Level represents the level of the rule.
    level: Option<Level>,
}

impl Rule for TypeEmpty {
    const NAME: &'static str = "type-empty";
    const LEVEL: Level = Level::Error;

    fn message(&self, _message: &Message) -> String {
        "type is empty".to_string()
    }

    fn validate(&self, message: &Message) -> Option<Violation> {
        if message
            .r#type
            .as_deref()
            .is_none_or(|s| s.trim().is_empty())
        {
            return Some(Violation {
                level: self.level.unwrap_or(Self::LEVEL),
                message: self.message(message),
            });
        }

        None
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
