use super::{Check, Level, Rule};
use crate::{message::Fields, result::Violation};
use serde::{Deserialize, Serialize};

/// FootersEmpty represents the footer-empty rule.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct FootersEmpty {
    /// Level represents the level of the rule.
    level: Option<Level>,
}

impl Check for FootersEmpty {
    const KEY: &'static str = "footers-empty";

    fn diagnostic(&self, _fields: &Fields<'_>) -> String {
        "footers are empty".to_string()
    }

    fn check(&self, fields: &Fields<'_>) -> Option<Violation> {
        (!fields.has_footers).then(|| Violation {
            level: self.level.unwrap_or(Self::LEVEL),
            message: self.diagnostic(fields),
        })
    }
}

impl Default for FootersEmpty {
    fn default() -> Self {
        Self {
            level: Some(Self::LEVEL),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::message::Message;

    #[test]
    fn test_non_empty_footer() {
        let rule = FootersEmpty::default();

        let mut f = HashMap::new();
        f.insert("Link".to_string(), "hello".to_string());

        let message = Message {
            body: Some("Hello world".to_string()),
            description: Some("broadcast $destroy event on scope destruction".to_string()),
            footers: Some(f),
            r#type: Some("feat".to_string()),
            raw: "feat(scope): broadcast $destroy event on scope destruction

Hello world

Link: hello"
                .to_string(),
            scope: Some("scope".to_string()),
            subject: Some("feat(scope): broadcast $destroy event on scope destruction".to_string()),
        };

        assert!(rule.validate(&message).is_none());
    }

    #[test]
    fn test_empty_footer() {
        let rule = FootersEmpty::default();
        let message = Message {
            body: None,
            description: None,
            footers: None,
            r#type: Some("feat".to_string()),
            raw: "feat(scope): broadcast $destroy event on scope destruction".to_string(),
            scope: Some("scope".to_string()),
            subject: None,
        };

        let violation = rule.validate(&message);
        assert!(violation.is_some());
        assert_eq!(violation.clone().unwrap().level, Level::Error);
        assert_eq!(violation.unwrap().message, "footers are empty".to_string());
    }
}
