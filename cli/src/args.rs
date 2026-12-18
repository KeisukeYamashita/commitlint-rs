use std::{
    ffi::OsString,
    io::{stdin, IsTerminal, Read},
    path::PathBuf,
};

use clap::Parser;

use commitlint_rs::git::{self, ReadCommitMessageOptions};

/// Cli represents the command line arguments.
///
/// Note that the arguments are following the [conventional-changelog/commitlint](https://commitlint.js.org/#/reference-cli)
/// command line interface to　reduce halation and ease onboarding of existing users.
#[derive(Parser, Debug, Default, PartialEq)]
#[command(author, about = "CLI to lint with conventional commits", long_about = None, version)]
pub struct Args {
    /// Path to the config file
    #[arg(short = 'g', long)]
    pub config: Option<PathBuf>,

    /// Directory to execute in
    #[arg(short = 'd', long, default_value = ".")]
    pub cwd: String,

    /// Read last commit from the specified file or fallbacks to ./.git/COMMIT_EDITMSG
    #[arg(short = 'e', long)]
    pub edit: Option<String>,

    /// Lower end of the commit range to lint
    #[arg(short = 'f', long)]
    pub from: Option<String>,

    /// Print resolved config
    #[arg(long = "print-config")]
    pub print_config: bool,

    /// Upper end of the commit range to lint
    #[arg(short = 't', long)]
    pub to: Option<String>,
}

impl Args {
    pub fn from_env() -> Self {
        let args: Vec<_> = std::env::args_os().collect();
        Self::common_args(&args).unwrap_or_else(|| Self::parse_from(args))
    }

    // Avoid building the clap command for stdin and the usual commit hook.
    // Leave option syntax, diagnostics and non-UTF-8 paths to clap.
    fn common_args(args: &[OsString]) -> Option<Self> {
        let mut parsed = Self {
            cwd: ".".into(),
            ..Self::default()
        };
        match args {
            [_] => {}
            [_, flag, path] => {
                let path = path.to_str()?;
                if path.is_empty() || path.starts_with('-') {
                    return None;
                }
                match flag.to_str()? {
                    "-e" | "--edit" => parsed.edit = Some(path.into()),
                    "-g" | "--config" => parsed.config = Some(path.into()),
                    _ => return None,
                }
            }
            _ => return None,
        }
        Some(parsed)
    }

    /// Check wether the commit message is from stdin or not.
    ///
    /// Inspired by https://github.com/conventional-changelog/commitlint/blob/af2f3a82d38ea0272578c8066565a0e6cf5810b0/%40commitlint/cli/src/cli.ts#L336
    fn has_stdin(&self) -> bool {
        !stdin().is_terminal()
    }

    /// Pass each input to the linter without keeping a batch of parsed messages.
    pub fn for_each_message(self, mut lint: impl FnMut(String)) {
        // Check first whether or not the --edit option was supplied. When running from tooling such as
        // `pre-commit`, stdin exists, so this needs to come first.
        if let Some(edit) = self.edit.as_deref() {
            if edit != "false" {
                let msg = std::fs::read_to_string(edit)
                    .unwrap_or_else(|_| panic!("Failed to read commit message from {}", edit));
                return lint(msg);
            }
        }

        // Otherwise, check for stdin and use the incoming text buffer from there if so.
        if self.has_stdin() {
            let mut buffer = String::new();
            stdin()
                .read_to_string(&mut buffer)
                .expect("Failed to read commit messages from stdin");
            return lint(buffer);
        }

        if self.from.is_some() || self.to.is_some() {
            // Reading directly from Git if from or to is specified.
            let config = ReadCommitMessageOptions {
                from: self.from,
                path: self.cwd,
                to: self.to,
            };

            for message in git::read(config) {
                lint(message);
            }
            return;
        }

        // Use git::edit_msg_path to correctly resolve COMMIT_EDITMSG, supporting git worktrees.
        let default_path = git::edit_msg_path(&self.cwd);
        let msg = std::fs::read_to_string(&default_path).unwrap_or_else(|_| {
            panic!(
                "Failed to read commit message from {}",
                default_path.display()
            )
        });
        lint(msg);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_args_match_clap() {
        for input in [
            vec!["commitlint"],
            vec!["commitlint", "-e", "file with spaces"],
            vec!["commitlint", "--edit", "false"],
            vec!["commitlint", "-g", "rules.yaml"],
            vec!["commitlint", "--config", "設定.json"],
        ] {
            let args: Vec<_> = input.iter().map(OsString::from).collect();
            assert_eq!(Args::common_args(&args), Some(Args::parse_from(input)));
        }
    }

    #[test]
    fn leaves_other_options_and_errors_to_clap() {
        for input in [
            vec!["commitlint", "--help"],
            vec!["commitlint", "--edit", "--version"],
            vec!["commitlint", "-g", ""],
            vec!["commitlint", "-e", "file", "--print-config"],
        ] {
            let args: Vec<_> = input.iter().map(OsString::from).collect();
            assert_eq!(Args::common_args(&args), None);
        }
    }
}
