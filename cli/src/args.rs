use std::{
    ffi::OsString,
    io::{self, IsTerminal, Read, stdin},
    path::PathBuf,
};

use clap::Parser;

use commitlint_rs::git;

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

    /// Lower bound of the commit range (exclusive). A range takes precedence over stdin.
    #[arg(short = 'f', long)]
    pub from: Option<String>,

    /// Print resolved config
    #[arg(long = "print-config")]
    pub print_config: bool,

    /// Upper bound of the commit range (inclusive, defaults to HEAD)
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

    pub fn for_each_message(self, mut lint: impl FnMut(&str)) -> io::Result<()> {
        // Hooks and CI often provide non-terminal stdin even with an explicit input.
        let path = if let Some(edit) = self.edit.filter(|edit| edit != "false") {
            PathBuf::from(edit)
        } else if self.from.is_some() || self.to.is_some() {
            return git::for_each_commit_ref(
                &self.cwd,
                self.from.as_deref(),
                self.to.as_deref(),
                lint,
            );
        } else if !stdin().is_terminal() {
            let mut buffer = String::new();
            stdin().read_to_string(&mut buffer)?;
            lint(&buffer);
            return Ok(());
        } else {
            git::edit_msg_path(&self.cwd)
        };
        let message = std::fs::read_to_string(&path)
            .map_err(|err| io::Error::new(err.kind(), format!("{}: {err}", path.display())))?;
        // The file of a commit hook still has the comments Git strips later.
        lint(&git::strip_comments(&message));
        Ok(())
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
