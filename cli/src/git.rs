use std::{collections::HashMap, env, path::PathBuf, process::Command};

/// ReadCommitMessageOptions represents the options for reading commit messages.
/// Transparently, it is defined to be similar to the behavior of the git log command.
#[derive(Clone, Debug)]
pub struct ReadCommitMessageOptions {
    /// From is the starting commit hash to read from.
    pub from: Option<String>,

    /// Path is the path to read commit messages from.
    pub path: String,

    /// To is the ending commit hash to read to.
    pub to: Option<String>,
}

/// Get the path to the COMMIT_EDITMSG file.
///
/// Use Git for linked worktrees, subdirectories and custom repository locations.
pub fn edit_msg_path(cwd: &str) -> PathBuf {
    let local = PathBuf::from(cwd).join(".git").join("COMMIT_EDITMSG");
    if env::var_os("GIT_DIR").is_none()
        && env::var_os("GIT_COMMON_DIR").is_none()
        && env::var_os("GIT_WORK_TREE").is_none()
        && local.is_file()
        && local.with_file_name("HEAD").is_file()
    {
        return local;
    }

    let output = Command::new("git")
        .current_dir(cwd)
        .arg("rev-parse")
        .arg("--git-path")
        .arg("COMMIT_EDITMSG")
        .output();

    let git_path = match output {
        Ok(output) if output.status.success() => {
            PathBuf::from(String::from_utf8_lossy(&output.stdout).trim())
        }
        _ => return local,
    };

    if git_path.is_absolute() {
        git_path
    } else {
        PathBuf::from(cwd).join(git_path)
    }
}

/// Get commit messages from git.
pub fn read(options: ReadCommitMessageOptions) -> Vec<String> {
    // Configure revision range following the git spec.
    //
    // See: https://git-scm.com/docs/git-log#Documentation/git-log.txt-ltrevision-rangegt
    //
    // Make a range if both `from` and `to` are specified, then assign from..to.
    // If both are not specified, then assign HEAD.
    let range = match (options.from, options.to) {
        (Some(from), Some(to)) => format!("{}..{}", from, to),
        (Some(from), None) => format!("{}..HEAD", from),
        (None, Some(to)) => format!("HEAD..{}", to),
        (None, None) => "HEAD".to_string(),
    };

    // See https://git-scm.com/docs/git-log
    let stdout = Command::new("git")
        .arg("log")
        .arg("--pretty=%B")
        .arg("--no-merges")
        .arg("--no-decorate")
        .arg("--reverse")
        .arg(range)
        .arg("--") // Explicitly specify the end of options as described https://git-scm.com/docs/git-log#Documentation/git-log.txt---ltpathgt82308203
        .arg(options.path)
        .output()
        .expect("Failed to execute git log")
        .stdout;

    let stdout = String::from_utf8_lossy(&stdout);
    extract_commit_messages(&stdout)
}

fn extract_commit_messages(input: &str) -> Vec<String> {
    let mut messages = Vec::new();
    let mut start = 0;
    let mut offset = 0;
    for line in input.split_inclusive('\n') {
        let header = line.strip_suffix('\n').unwrap_or(line);
        if let Some(hash) = header.strip_prefix("commit ") {
            if hash.len() == 40 && hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
                messages.push(input[start..offset].trim().replace("\r\n", "\n"));
                start = offset + line.len();
            }
        }
        offset += line.len();
    }
    messages.push(input[start..].trim().replace("\r\n", "\n"));
    messages
}

/// Parse a commit message and return the subject, body, and footers.
///
/// Please refer the official documentation for the commit message format.
/// See: https://www.conventionalcommits.org/en/v1.0.0/#summary
///
/// ```ignore
/// <type>[optional scope]: <description> <-- Subject
///
/// [optional body] <-- Body
///
/// [optional footer(s)] <-- Footer
/// ```
pub fn parse_commit_message(
    message: &str,
) -> (String, Option<String>, Option<HashMap<String, String>>) {
    let mut lines = message.lines().map(str::trim);
    let subject = lines.next().unwrap_or_default().to_owned();
    let mut body = lines.find(|line| !line.is_empty()).map(str::to_owned);
    if let Some(body) = &mut body {
        for line in lines.by_ref().take_while(|line| !line.is_empty()) {
            body.push('\n');
            body.push_str(line);
        }
    }

    let mut footer = None;
    for line in lines {
        if let Some((key, value)) = line.split_once(':') {
            footer
                .get_or_insert_with(HashMap::new)
                .insert(key.trim().to_owned(), value.trim().to_owned());
        }
    }
    (subject, body, footer)
}

/// Parse a commit message subject and return the type, scope, and description.
///
/// Note that exclamation mark is not respected as the existing commitlint
/// does not have any rules for it.
/// See: https://commitlint.js.org/reference/rules.html
pub fn parse_subject(subject: &str) -> (Option<String>, Option<String>, Option<String>) {
    match split_subject(subject) {
        Some((kind, scope, description)) => (
            Some(kind.to_owned()),
            scope.map(str::to_owned),
            Some(description.to_owned()),
        ),
        None => (None, None, Some(subject.to_owned())),
    }
}

// Match the Unicode \w+ type without compiling a regex on every CLI invocation.
fn split_subject(subject: &str) -> Option<(&str, Option<&str>, &str)> {
    let (kind, rest) = subject.split_at(subject.find(['(', '!', ':'])?);
    if kind.is_empty() || !kind.chars().all(regex_syntax::is_word_character) {
        return None;
    }

    let (scope, rest) = if let Some(scoped) = rest.strip_prefix('(') {
        let (scope, rest) = scoped.split_once(')')?;
        if scope.is_empty() {
            return None;
        }
        (Some(scope), rest)
    } else {
        (None, rest)
    };

    let rest = rest.strip_prefix('!').unwrap_or(rest).strip_prefix(':')?;
    let description = rest.strip_prefix(char::is_whitespace).unwrap_or(rest);
    if description.contains('\n') {
        return None;
    }
    Some((kind, scope, description))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_messages_at_complete_git_headers_only() {
        let hash = "a1".repeat(20);
        let log = format!("feat: first\r\n\r\ncommit short\ncommit {hash}\nfix: last\n");
        assert_eq!(
            extract_commit_messages(&log),
            ["feat: first\n\ncommit short", "fix: last"]
        );
        assert_eq!(extract_commit_messages(""), [""]);
    }

    #[test]
    fn subject_parser_matches_original_grammar() {
        let grammar = regex::Regex::new(r"^(\w+)(?:\(([^)]+)\))?!?:\s?(.*)$").unwrap();
        for kind in ["feat", "修正", "a_1", "e\u{301}", "bad-type", "🚀", ""] {
            for scope in ["", "(cli)", "(a:b)", "(a(b)", "()", "(unclosed", "(extra))"] {
                for tail in [":ok", "!:  text", ":\u{3000}日本語", "!!:", ":a\nb", ":\n"] {
                    let input = format!("{kind}{scope}{tail}");
                    let expected = grammar.captures(&input).map(|m| {
                        let field = |i| m.get(i).map(|v| v.as_str());
                        (field(1).unwrap(), field(2), field(3).unwrap())
                    });
                    assert_eq!(split_subject(&input), expected, "{input:?}");
                }
            }
        }
    }

    #[test]
    fn trims_body_lines_and_splits_footers_at_first_colon() {
        let (subject, body, footers) = parse_commit_message(
            " fix: issue \r\n\r\n  first \r\n second \r\n \r\nignored\r\n Link : https://example.org ",
        );
        assert_eq!(subject, "fix: issue");
        assert_eq!(body.as_deref(), Some("first\nsecond"));
        assert_eq!(footers.unwrap()["Link"], "https://example.org");
    }

    #[test]
    fn test_edit_msg_path() {
        let path = edit_msg_path(".");
        assert!(path.to_str().unwrap().contains("COMMIT_EDITMSG"));
    }

    #[test]
    fn test_single_line_parse_commit_message() {
        let input = "feat(cli): add dummy option";
        let (subject, body, footer) = parse_commit_message(input);
        assert_eq!(subject, "feat(cli): add dummy option");
        assert_eq!(body, None);
        assert_eq!(footer, None);
    }

    #[test]
    fn test_body_parse_commit_message() {
        let input = "feat(cli): add dummy option

Hello, there!";
        let (subject, body, footer) = parse_commit_message(input);
        assert_eq!(subject, "feat(cli): add dummy option");
        assert_eq!(body, Some("Hello, there!".to_string()));
        assert_eq!(footer, None);
    }

    #[test]
    fn test_footer_parse_commit_message() {
        let input = "feat(cli): add dummy option

Hello, there!

Link: Hello";
        let (subject, body, footer) = parse_commit_message(input);

        let mut f = HashMap::new();
        f.insert("Link".to_string(), "Hello".to_string());
        assert_eq!(subject, "feat(cli): add dummy option");
        assert_eq!(body, Some("Hello, there!".to_string()));
        assert!(footer.is_some());
        assert_eq!(f.get("Link"), Some(&"Hello".to_string()));
    }

    #[test]
    fn test_footer_with_multiline_body_parse_commit_message() {
        let input = "feat(cli): add dummy option

Hello, there!
I'm from Japan!

Link: Hello";
        let (subject, body, footer) = parse_commit_message(input);

        let mut f = HashMap::new();
        f.insert("Link".to_string(), "Hello".to_string());
        assert_eq!(subject, "feat(cli): add dummy option");
        assert_eq!(
            body,
            Some(
                "Hello, there!
I'm from Japan!"
                    .to_string()
            )
        );
        assert!(footer.is_some());
        assert_eq!(f.get("Link"), Some(&"Hello".to_string()));
    }

    #[test]
    fn test_multiple_footers_parse_commit_message() {
        let input = "feat(cli): add dummy option

Hello, there!

Link: Hello
Name: Keke";
        let (subject, body, footer) = parse_commit_message(input);

        assert_eq!(subject, "feat(cli): add dummy option");
        assert_eq!(body, Some("Hello, there!".to_string()));
        assert!(footer.is_some());
        assert_eq!(
            footer.clone().unwrap().get("Link"),
            Some(&"Hello".to_string())
        );
        assert_eq!(footer.unwrap().get("Name"), Some(&"Keke".to_string()));
    }

    #[test]
    fn test_parse_subject_with_scope() {
        let input = "feat(cli): add dummy option";
        assert_eq!(
            parse_subject(input),
            (
                Some("feat".to_string()),
                Some("cli".to_string()),
                Some("add dummy option".to_string())
            )
        );
    }

    #[test]
    fn test_parse_subject_with_emphasized_type_with_scope() {
        let input = "feat(cli)!: add dummy option";
        assert_eq!(
            parse_subject(input),
            (
                Some("feat".to_string()),
                Some("cli".to_string()),
                Some("add dummy option".to_string())
            )
        );
    }

    #[test]
    fn test_parse_subject_without_scope() {
        let input = "feat: add dummy option";
        assert_eq!(
            parse_subject(input),
            (
                Some("feat".to_string()),
                None,
                Some("add dummy option".to_string())
            )
        );
    }

    #[test]
    fn test_parse_subject_with_emphasized_type_without_scope() {
        let input = "feat!: add dummy option";
        assert_eq!(
            parse_subject(input),
            (
                Some("feat".to_string()),
                None,
                Some("add dummy option".to_string())
            )
        );
    }

    #[test]
    fn test_parse_subject_with_empty_description() {
        let input = "feat(cli): ";
        assert_eq!(
            parse_subject(input),
            (
                Some("feat".to_string()),
                Some("cli".to_string()),
                Some("".to_string())
            )
        );
    }

    #[test]
    fn test_parse_subject_with_empty_scope() {
        let input = "feat: add dummy commit";
        assert_eq!(
            parse_subject(input),
            (
                Some("feat".to_string()),
                None,
                Some("add dummy commit".to_string())
            )
        );
    }

    #[test]
    fn test_parse_subject_without_message() {
        let input = "";
        assert_eq!(parse_subject(input), (None, None, Some("".to_string())));
    }

    #[test]
    fn test_parse_subject_with_error_message() {
        let input = "test";
        assert_eq!(parse_subject(input), (None, None, Some("test".to_string())));
    }
}
