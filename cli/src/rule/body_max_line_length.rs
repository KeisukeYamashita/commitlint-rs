use super::{Check, Level, Rule};
use crate::{message::Fields, result::Violation};
use serde::{Deserialize, Serialize};

/// BodyMaxLineLength represents the body-max-line-length rule.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct BodyMaxLineLength {
    /// Level represents the level of the rule.
    level: Option<Level>,

    /// Length represents the maximum length of each line of the body.
    length: usize,
}

impl Check for BodyMaxLineLength {
    const KEY: &'static str = "body-max-line-length";

    fn diagnostic(&self, _fields: &Fields<'_>) -> String {
        format!("body has a line longer than {} characters", self.length)
    }

    fn check(&self, fields: &Fields<'_>) -> Option<Violation> {
        fields
            .body
            .is_some_and(|body| {
                body.lines()
                    .any(|line| line.len() > self.length && line.chars().nth(self.length).is_some())
            })
            .then(|| Violation {
                level: self.level.unwrap_or(Self::LEVEL),
                message: self.diagnostic(fields),
            })
    }
}

impl Default for BodyMaxLineLength {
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

    fn message(body: Option<&str>) -> Message {
        Message {
            body: body.map(str::to_owned),
            description: Some("add new flag".to_string()),
            footers: None,
            r#type: Some("feat".to_string()),
            raw: "feat: add new flag".to_string(),
            scope: None,
            subject: Some("feat: add new flag".to_string()),
        }
    }

    #[test]
    fn test_no_body() {
        let rule = BodyMaxLineLength::default();
        assert!(rule.validate(&message(None)).is_none());
    }

    #[test]
    fn test_short_lines() {
        let rule = BodyMaxLineLength {
            length: 5,
            ..Default::default()
        };
        assert!(rule.validate(&message(Some("Hello\n\nworld"))).is_none());
    }

    #[test]
    fn test_long_line() {
        let rule = BodyMaxLineLength {
            length: 5,
            ..Default::default()
        };
        let violation = rule.validate(&message(Some("Hello\nworld!"))).unwrap();
        assert_eq!(violation.level, Level::Error);
        assert_eq!(
            violation.message,
            "body has a line longer than 5 characters"
        );
    }
}
