mod args;

use args::Args;
use commitlint_rs::{config, message::validate_str, rule::Level};
use std::process::exit;

fn main() {
    let mut args = Args::from_env();

    let config = match config::load(args.config.take()) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("Failed to load config: {err}");
            exit(1)
        }
    };

    if args.print_config {
        println!("{config}");
    }

    let mut has_error = false;
    if let Err(err) = args.for_each_message(|raw| {
        for violation in validate_str(raw, &config).violations {
            match violation.level {
                Level::Error => {
                    eprintln!("{}", violation.message);
                    has_error = true;
                }
                Level::Warning => println!("{}", violation.message),
                Level::Ignore => {}
            }
        }
    }) {
        eprintln!("Failed to read commit messages: {err}");
        exit(1)
    }

    if has_error {
        exit(1)
    }
}
