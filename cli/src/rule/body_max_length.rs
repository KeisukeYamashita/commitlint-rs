use super::{Check, Level, Rule};
use crate::{message::Fields, result::Violation};
use serde::{Deserialize, Serialize};

/// BodyMaxLength represents the body-max-length rule.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct BodyMaxLength {
    /// Level represents the level of the rule.
    level: Option<Level>,

    /// Length represents the maximum length of the body.
    length: usize,
}

impl Check for BodyMaxLength {
    const KEY: &'static str = "body-max-length";

    fn diagnostic(&self, _fields: &Fields<'_>) -> String {
        format!("body is longer than {} characters", self.length)
    }

    fn check(&self, fields: &Fields<'_>) -> Option<Violation> {
        fields
            .body
            .is_some_and(|body| exceeds_limit(body, self.length))
            .then(|| Violation {
                level: self.level.unwrap_or(Self::LEVEL),
                message: self.diagnostic(fields),
            })
    }
}

impl Default for BodyMaxLength {
    fn default() -> Self {
        Self {
            level: Some(Self::LEVEL),
            length: 72,
        }
    }
}

fn exceeds_limit(body: &str, limit: usize) -> bool {
    if body.len() <= limit {
        return false;
    }
    let mut chars = body.chars();
    for _ in 0..limit {
        match chars.next() {
            None => return false,
            Some('\r') if chars.as_str().starts_with('\n') => {
                chars.next();
            }
            _ => {}
        }
    }
    chars.next().is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::message::Message;

    #[test]
    fn test_long_body() {
        let rule = BodyMaxLength {
            length: usize::MAX,
            ..Default::default()
        };
        let message = Message {
            body: Some("Hello world".to_string()),
            description: Some("broadcast $destroy event on scope destruction".to_string()),
            footers: None,
            r#type: Some("feat".to_string()),
            raw: "feat(scope): broadcast $destroy event on scope destruction

Hey!"
                .to_string(),
            scope: Some("scope".to_string()),
            subject: Some("feat(scope): broadcast $destroy event on scope destruction".to_string()),
        };

        assert!(rule.validate(&message).is_none());
    }

    #[test]
    fn test_no_body() {
        let rule = BodyMaxLength {
            length: usize::MAX,
            ..Default::default()
        };
        let message = Message {
            body: None,
            description: Some("broadcast $destroy event on scope destruction".to_string()),
            footers: None,
            r#type: Some("feat".to_string()),
            raw: "feat(scope): broadcast $destroy event on scope destruction".to_string(),
            scope: Some("scope".to_string()),
            subject: Some("feat(scope): broadcast $destroy event on scope destruction".to_string()),
        };

        assert!(rule.validate(&message).is_none());
    }

    #[test]
    fn test_short_body() {
        let rule = BodyMaxLength {
            length: 10,
            ..Default::default()
        };
        let message = Message {
            body: Some("Hello, I'm a long body".to_string()),
            description: None,
            footers: None,
            r#type: Some("feat".to_string()),
            raw: "feat(scope): broadcast $destroy event on scope destruction

Hello, I'm a long body"
                .to_string(),
            scope: Some("scope".to_string()),
            subject: None,
        };

        let violation = rule.validate(&message);
        assert!(violation.is_some());
        assert_eq!(violation.clone().unwrap().level, Level::Error);
        assert_eq!(
            violation.unwrap().message,
            format!("body is longer than {} characters", rule.length)
        );
    }
}
