use std::{
    collections::HashMap,
    env,
    io::{self, BufRead, BufReader},
    path::PathBuf,
    process::{Command, Stdio},
};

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

/// Collect messages matching a pathspec for callers that need the whole list.
pub fn read(options: ReadCommitMessageOptions) -> Vec<String> {
    let mut messages = Vec::new();
    let mut command = log_command(options.from.as_deref(), options.to.as_deref());
    command.arg(options.path);
    stream_log(command, |message| {
        messages.push(message.trim().replace("\r\n", "\n"));
    })
    .expect("Failed to read git log");
    messages
}

/// Visit each non-merge commit in the range, oldest first, using one Git process.
pub fn for_each_commit(
    cwd: &str,
    from: Option<&str>,
    to: Option<&str>,
    visit: impl FnMut(String),
) -> io::Result<()> {
    let mut command = log_command(from, to);
    // A pathspec would make Git compare trees and omit commits with no file changes.
    command.current_dir(cwd);
    stream_log(command, visit)
}

fn log_command(from: Option<&str>, to: Option<&str>) -> Command {
    let range = match (from, to) {
        (None, None) => "HEAD".to_owned(),
        _ => format!("{}..{}", from.unwrap_or("HEAD"), to.unwrap_or("HEAD")),
    };

    // NUL terminates each raw message, including empty messages. A line that
    // looks like a Git header inside the body is ordinary message text.
    let mut command = Command::new("git");
    command.args([
        "log",
        "--format=%B",
        "-z",
        "--no-merges",
        "--no-decorate",
        "--no-show-signature",
        "--reverse",
        "--end-of-options",
        &range,
        "--",
    ]);
    command
}

fn stream_log(mut command: Command, visit: impl FnMut(String)) -> io::Result<()> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()?;
    let stdout = child.stdout.take().expect("git stdout is piped");
    let result = read_messages(BufReader::new(stdout), visit);
    // Reap Git even if the pipe failed before EOF.
    let status = child.wait()?;
    result?;
    if !status.success() {
        return Err(io::Error::other(format!("git log failed with {status}")));
    }
    Ok(())
}

fn read_messages(reader: impl BufRead, mut visit: impl FnMut(String)) -> io::Result<()> {
    for record in reader.split(0) {
        let message = String::from_utf8(record?)
            .unwrap_or_else(|err| String::from_utf8_lossy(err.as_bytes()).into_owned());
        visit(message);
    }
    Ok(())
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
    fn reads_nul_terminated_messages_across_buffer_boundaries() {
        let first = format!("feat: 一\r\n\r\ncommit {}\n", "a1".repeat(20));
        let log = format!("{first}\0\0fix: last\0");
        let mut messages = Vec::new();
        read_messages(BufReader::with_capacity(3, log.as_bytes()), |msg| {
            messages.push(msg)
        })
        .unwrap();
        assert_eq!(messages, [first.as_str(), "", "fix: last"]);
    }

    #[test]
    fn empty_log_has_no_messages() {
        read_messages(&b""[..], |_| panic!("unexpected message")).unwrap();
    }

    #[test]
    fn invalid_utf8_does_not_affect_the_next_message() {
        let mut messages = Vec::new();
        read_messages(&b"fix: \xff\0feat: ok\0"[..], |msg| messages.push(msg)).unwrap();
        assert_eq!(messages, ["fix: �", "feat: ok"]);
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
