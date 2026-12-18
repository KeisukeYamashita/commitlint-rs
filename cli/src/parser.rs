//! [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/#specification)

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyntaxError {
    EmptySubject,
    MissingType,
    InvalidType,
    InvalidScope,
    InvalidSeparator,
    EmptyDescription,
    MissingBlankLine,
    MissingFooterSeparator,
    InvalidBreakingChange,
    EmptyFooter,
}

impl fmt::Display for SyntaxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::EmptySubject => "subject is empty",
            Self::MissingType => "type is empty",
            Self::InvalidType => "invalid commit type",
            Self::InvalidScope => "scope must be non-empty and enclosed in parentheses",
            Self::InvalidSeparator => "expected ': ' after the type, scope or '!'",
            Self::EmptyDescription => "description is empty",
            Self::MissingBlankLine => "expected a blank line after the subject",
            Self::MissingFooterSeparator => {
                "expected a blank line before the breaking change footer"
            }
            Self::InvalidBreakingChange => {
                "expected 'BREAKING CHANGE: ' or 'BREAKING-CHANGE: ' followed by a description"
            }
            Self::EmptyFooter => "footer value is empty",
        })
    }
}

impl std::error::Error for SyntaxError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Footer<'a> {
    pub token: &'a str,
    pub separator: &'a str,
    pub value: &'a str,
}

impl Footer<'_> {
    pub fn is_breaking(&self) -> bool {
        matches!(self.token, "BREAKING CHANGE" | "BREAKING-CHANGE")
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Commit<'a> {
    pub subject: &'a str,
    pub kind: &'a str,
    pub scope: Option<&'a str>,
    pub bang: bool,
    pub description: &'a str,
    pub body: Option<&'a str>,
    pub footers: Vec<Footer<'a>>,
}

impl<'a> Commit<'a> {
    /// An explicit footer takes precedence over `!`.
    pub fn breaking_change(&self) -> Option<&'a str> {
        self.footers
            .iter()
            .find(|f| f.is_breaking())
            .map(|f| f.value)
            .or_else(|| self.bang.then_some(self.description))
    }

    pub fn is_breaking(&self) -> bool {
        self.bang || self.footers.iter().any(Footer::is_breaking)
    }

    pub fn footer_values<'b>(&'b self, token: &'b str) -> impl Iterator<Item = &'a str> + 'b {
        self.footers
            .iter()
            .filter(move |footer| {
                if footer.is_breaking() {
                    matches!(token, "BREAKING CHANGE" | "BREAKING-CHANGE")
                } else {
                    eq_ignore_case(footer.token, token)
                }
            })
            .map(|footer| footer.value)
    }
}

pub(crate) fn eq_ignore_case(a: &str, b: &str) -> bool {
    if a.is_ascii() && b.is_ascii() {
        a.eq_ignore_ascii_case(b)
    } else {
        a.chars()
            .flat_map(char::to_lowercase)
            .eq(b.chars().flat_map(char::to_lowercase))
    }
}

fn token(text: &str) -> bool {
    text.split('-')
        .all(|part| !part.is_empty() && part.chars().all(regex_syntax::is_word_character))
}

pub(crate) fn header(subject: &str) -> Result<Commit<'_>, SyntaxError> {
    if subject.trim().is_empty() {
        return Err(SyntaxError::EmptySubject);
    }
    let end = subject
        .find(['(', '!', ':'])
        .ok_or(SyntaxError::MissingType)?;
    let (kind, rest) = subject.split_at(end);
    if kind.is_empty() {
        return Err(SyntaxError::MissingType);
    }
    if !token(kind) {
        return Err(SyntaxError::InvalidType);
    }

    let (scope, rest) = if let Some(scoped) = rest.strip_prefix('(') {
        let (scope, rest) = scoped.split_once(')').ok_or(SyntaxError::InvalidScope)?;
        if scope.is_empty() || scope.trim() != scope || scope.contains(['(', '\n', '\r']) {
            return Err(SyntaxError::InvalidScope);
        }
        (Some(scope), rest)
    } else {
        (None, rest)
    };

    let bang = rest.starts_with('!');
    let rest = rest.strip_prefix('!').unwrap_or(rest);
    let description = match rest {
        ":" => "",
        _ => rest
            .strip_prefix(": ")
            .ok_or(SyntaxError::InvalidSeparator)?,
    };
    if description.contains(['\n', '\r']) {
        return Err(SyntaxError::InvalidSeparator);
    }
    let description = description.trim_end();
    if description.starts_with(char::is_whitespace) {
        return Err(SyntaxError::InvalidSeparator);
    }
    Ok(Commit {
        subject,
        kind,
        scope,
        bang,
        description,
        body: None,
        footers: Vec::new(),
    })
}

/// Preserves line endings and footer order.
///
/// ```
/// use commitlint_rs::parser::parse;
/// let commit = parse("feat(api)!: remove v1\n\nRefs #42").unwrap();
/// assert_eq!(commit.breaking_change(), Some("remove v1"));
/// assert_eq!(commit.footer_values("refs").next(), Some("42"));
/// ```
pub fn parse(raw: &str) -> Result<Commit<'_>, SyntaxError> {
    parse_fields(raw, true).map(|(commit, _)| commit)
}

pub(crate) fn parse_fields(
    raw: &str,
    collect_footers: bool,
) -> Result<(Commit<'_>, bool), SyntaxError> {
    let (subject, rest) = split_subject(raw);
    let mut commit = header(subject)?;
    if commit.description.is_empty() {
        return Err(SyntaxError::EmptyDescription);
    }
    if rest.is_empty() {
        return Ok((commit, false));
    }
    let (body, has_footers) = sections(rest, collect_footers.then_some(&mut commit.footers))?;
    commit.body = body;
    Ok((commit, has_footers))
}

pub(crate) fn split_subject(raw: &str) -> (&str, &str) {
    match raw.split_once('\n') {
        Some((line, rest)) => (line.strip_suffix('\r').unwrap_or(line), rest),
        None => (raw, ""),
    }
}

fn breaking_token(line: &str) -> Option<&str> {
    let prefix = line.get(.."BREAKING CHANGE".len())?;
    if !prefix.eq_ignore_ascii_case("BREAKING CHANGE")
        && !prefix.eq_ignore_ascii_case("BREAKING-CHANGE")
    {
        return None;
    }
    let suffix = line[prefix.len()..].trim_start();
    (suffix.is_empty() || suffix.starts_with([':', '#'])).then_some(prefix)
}

fn footer_start(line: &str) -> Result<Option<Footer<'_>>, SyntaxError> {
    if let Some(prefix) = breaking_token(line) {
        if !matches!(prefix, "BREAKING CHANGE" | "BREAKING-CHANGE") {
            return Err(SyntaxError::InvalidBreakingChange);
        }
        let value = line[prefix.len()..]
            .strip_prefix(": ")
            .ok_or(SyntaxError::InvalidBreakingChange)?;
        return Ok(Some(Footer {
            token: prefix,
            separator: ": ",
            value,
        }));
    }

    let Some(end) = line.find([':', ' ']) else {
        return Ok(None);
    };
    let (key, rest) = line.split_at(end);
    let separator = if rest.starts_with(": ") {
        ": "
    } else if rest.starts_with(" #") {
        " #"
    } else {
        return Ok(None);
    };
    if !token(key) {
        return Ok(None);
    }
    Ok(Some(Footer {
        token: key,
        separator,
        value: &rest[2..],
    }))
}

pub(crate) fn sections<'a>(
    rest: &'a str,
    mut footers: Option<&mut Vec<Footer<'a>>>,
) -> Result<(Option<&'a str>, bool), SyntaxError> {
    let (first, rest) = rest.split_once('\n').unwrap_or((rest, ""));
    if !first.trim().is_empty() {
        return Err(SyntaxError::MissingBlankLine);
    }

    // A malformed BREAKING marker can lack both separators.
    let body = rest.trim_end_matches(['\r', '\n']);
    if body.len() > 4096
        && !body.starts_with(char::is_whitespace)
        && !body.ends_with(char::is_whitespace)
        && memchr::memchr2(b':', b'#', body.as_bytes()).is_none()
        && memchr::memchr2(b'B', b'b', body.as_bytes()).is_none()
    {
        return Ok((Some(body), false));
    }

    let mut offset = 0;
    let mut body_start = None;
    let mut body_end = 0;
    let mut finish = |mut footer: Footer<'a>, value: &'a str| {
        footer.value = value.trim_end_matches(['\r', '\n']);
        if footer.value.trim().is_empty() {
            return Err(if footer.is_breaking() {
                SyntaxError::InvalidBreakingChange
            } else {
                SyntaxError::EmptyFooter
            });
        }
        if let Some(output) = &mut footers {
            output.push(footer);
        }
        Ok(())
    };
    let mut pending: Option<(Footer<'_>, usize)> = None;
    let mut boundary = true;
    for chunk in rest.split_inclusive('\n') {
        let line = chunk.trim_end_matches(['\r', '\n']);
        let blank = line.trim().is_empty();
        if !blank && (boundary || pending.is_some()) {
            if let Some(footer) = footer_start(line)? {
                if let Some((prev, start)) = pending {
                    finish(prev, &rest[start..offset])?;
                }
                pending = Some((footer, offset + line.len() - footer.value.len()));
            }
        } else if line.starts_with(['B', 'b']) && breaking_token(line).is_some() {
            return Err(SyntaxError::MissingFooterSeparator);
        }
        if !blank && pending.is_none() {
            body_start.get_or_insert(offset);
            body_end = offset + line.len();
        }
        boundary = blank;
        offset += chunk.len();
    }
    if let Some((footer, start)) = pending {
        finish(footer, &rest[start..])?;
    }
    Ok((
        body_start.map(|start| &rest[start..body_end]),
        pending.is_some(),
    ))
}
