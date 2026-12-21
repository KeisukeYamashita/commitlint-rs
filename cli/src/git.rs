use std::{
    borrow::Cow,
    collections::HashMap,
    env,
    io::{self, BufRead, BufReader},
    path::PathBuf,
    process::{Command, Stdio},
};

#[derive(Clone, Debug)]
pub struct ReadCommitMessageOptions {
    /// Exclusive lower bound.
    pub from: Option<String>,
    pub path: String,
    /// Inclusive upper bound.
    pub to: Option<String>,
}

/// Resolve `COMMIT_EDITMSG`, including in linked worktrees.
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

const SCISSORS: &str = "# ------------------------ >8 ------------------------";

/// Drop what Git removes from an edited message: comment lines and
/// everything from the scissors line added by `git commit --verbose`.
pub fn strip_comments(message: &str) -> Cow<'_, str> {
    let Some((first, _)) = message
        .match_indices('#')
        .find(|&(i, _)| i == 0 || message.as_bytes()[i - 1] == b'\n')
    else {
        return Cow::Borrowed(message);
    };

    // Git normally appends comments. Only copy if more message text follows.
    let mut stripped = Cow::Borrowed(&message[..first]);
    for line in message[first..].split_inclusive('\n') {
        if !line.starts_with('#') {
            stripped.to_mut().push_str(line);
        } else if line.trim_end_matches(['\r', '\n']) == SCISSORS {
            break;
        }
    }
    stripped
}

/// Collect messages matching a Git pathspec.
pub fn read(options: ReadCommitMessageOptions) -> Vec<String> {
    let mut messages = Vec::new();
    let mut command = log_command(options.from.as_deref(), options.to.as_deref());
    command.arg(options.path);
    stream_log(command, |message| {
        messages.push(message.trim_end_matches(['\r', '\n']).replace("\r\n", "\n"));
    })
    .expect("Failed to read git log");
    messages
}

/// Visit non-merge commits oldest first.
pub fn for_each_commit(
    cwd: &str,
    from: Option<&str>,
    to: Option<&str>,
    mut visit: impl FnMut(String),
) -> io::Result<()> {
    for_each_commit_ref(cwd, from, to, |message| visit(message.to_owned()))
}

pub fn for_each_commit_ref(
    cwd: &str,
    from: Option<&str>,
    to: Option<&str>,
    visit: impl FnMut(&str),
) -> io::Result<()> {
    let mut command = log_command(from, to);
    // A pathspec would omit empty commits.
    command.current_dir(cwd);
    stream_log(command, visit)
}

fn log_command(from: Option<&str>, to: Option<&str>) -> Command {
    let range = match (from, to) {
        (None, None) => "HEAD".to_owned(),
        _ => format!("{}..{}", from.unwrap_or("HEAD"), to.unwrap_or("HEAD")),
    };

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

fn stream_log(mut command: Command, visit: impl FnMut(&str)) -> io::Result<()> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()?;
    let stdout = child.stdout.take().expect("git stdout is piped");
    let result = read_messages(BufReader::new(stdout), visit);
    let status = child.wait()?;
    result?;
    if !status.success() {
        return Err(io::Error::other(format!("git log failed with {status}")));
    }
    Ok(())
}

fn read_messages(mut reader: impl BufRead, mut visit: impl FnMut(&str)) -> io::Result<()> {
    let mut record = Vec::new();
    while reader.read_until(0, &mut record)? != 0 {
        let message = record.strip_suffix(&[0]).unwrap_or(&record);
        match str::from_utf8(message) {
            Ok(text) => visit(text),
            Err(_) => visit(&String::from_utf8_lossy(message)),
        }
        record.clear();
    }
    Ok(())
}

/// Use [crate::parser::parse] to preserve footer order and duplicate keys.
pub fn parse_commit_message(
    message: &str,
) -> (String, Option<String>, Option<HashMap<String, String>>) {
    let (subject, rest) = crate::parser::split_subject(message);
    let mut footers = Vec::new();
    let Ok((body, _)) = crate::parser::sections(rest, Some(&mut footers)) else {
        return (subject.to_owned(), None, None);
    };
    (
        subject.to_owned(),
        body.map(normalize_lines),
        footer_map(&footers),
    )
}

fn normalize_lines(text: &str) -> String {
    text.replace("\r\n", "\n")
}

fn footer_map(footers: &[crate::parser::Footer<'_>]) -> Option<HashMap<String, String>> {
    if footers.is_empty() {
        return None;
    }
    let mut map = HashMap::new();
    for footer in footers {
        let token = if footer.is_breaking() {
            "BREAKING CHANGE"
        } else {
            footer.token
        };
        let value = normalize_lines(footer.value);
        map.entry(token.to_owned())
            .and_modify(|prev: &mut String| {
                prev.push('\n');
                prev.push_str(&value);
            })
            .or_insert(value);
    }
    Some(map)
}

/// Returns the type, scope and description, omitting `!`.
pub fn parse_subject(subject: &str) -> (Option<String>, Option<String>, Option<String>) {
    match crate::parser::header(subject) {
        Ok(header) => (
            Some(header.kind.to_owned()),
            header.scope.map(str::to_owned),
            Some(header.description.to_owned()),
        ),
        Err(_) => (None, None, Some(subject.to_owned())),
    }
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
            messages.push(msg.to_owned())
        })
        .unwrap();
        assert_eq!(messages, [first.as_str(), "", "fix: last"]);
    }

    #[test]
    fn empty_log_has_no_messages() {
        read_messages(&b""[..], |_| panic!("unexpected message")).unwrap();
    }

    #[test]
    fn short_and_unterminated_records_after_a_large_commit() {
        let first = "a".repeat(65536);
        let log = format!("{first}\0x\0\0last");
        let mut expected = [first.as_str(), "x", "", "last"].into_iter();
        read_messages(BufReader::with_capacity(128, log.as_bytes()), |message| {
            assert_eq!(Some(message), expected.next());
        })
        .unwrap();
        assert_eq!(expected.next(), None);
    }

    #[test]
    fn invalid_utf8_does_not_affect_the_next_message() {
        let mut messages = Vec::new();
        read_messages(&b"fix: \xff\0feat: ok\0"[..], |msg| {
            messages.push(msg.to_owned())
        })
        .unwrap();
        assert_eq!(messages, ["fix: �", "feat: ok"]);
    }

    #[test]
    fn preserves_indentation_and_paragraphs_and_splits_footers_at_first_colon() {
        let (subject, body, footers) = parse_commit_message(
            "fix: issue\r\n\r\n  first \r\n second \r\n\r\nthird\r\n\r\nLink: https://example.org",
        );
        assert_eq!(subject, "fix: issue");
        assert_eq!(body.as_deref(), Some("  first \n second \n\nthird"));
        assert_eq!(footers.unwrap()["Link"], "https://example.org");
    }

    #[test]
    fn trailing_comments_do_not_copy_the_message() {
        let input = "feat: a\n# note\n# ------------------------ >8 ------------------------\ndiff";
        assert!(matches!(strip_comments(input), Cow::Borrowed("feat: a\n")));
        assert_eq!(
            strip_comments("feat: a\n# note\n\nbody\n# end"),
            "feat: a\n\nbody\n"
        );
    }

    #[test]
    fn strips_comment_lines_and_everything_below_the_scissors() {
        for (input, expected) in [
            ("feat: a\n\nRefs #1\n", "feat: a\n\nRefs #1\n"),
            ("feat: 一#1\n# note\n", "feat: 一#1\n"),
            ("feat: a\n# note\n#\n", "feat: a\n"),
            (
                "# top\r\nfeat: a\r\n\r\n #1 stays\r\n",
                "feat: a\r\n\r\n #1 stays\r\n",
            ),
            (
                "feat: a\n\nbody\n# note\n# ------------------------ >8 ------------------------\n# Do not modify\ndiff --git a/a b/a\n+#1\n",
                "feat: a\n\nbody\n",
            ),
        ] {
            assert_eq!(strip_comments(input), expected, "{input:?}");
        }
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

        assert_eq!(subject, "feat(cli): add dummy option");
        assert_eq!(body, Some("Hello, there!".to_string()));
        assert!(footer.is_some());
        assert_eq!(footer.unwrap()["Link"], "Hello");
    }

    #[test]
    fn test_footer_with_multiline_body_parse_commit_message() {
        let input = "feat(cli): add dummy option

Hello, there!
I'm from Japan!

Link: Hello";
        let (subject, body, footer) = parse_commit_message(input);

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
        assert_eq!(footer.unwrap()["Link"], "Hello");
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
