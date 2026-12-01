use std::process::ExitCode;

use sword_cli::cli::{self, Command};
use sword_cli::commands::{generate, new};
use sword_cli::output;

fn main() -> ExitCode {
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(error) => {
            output::error(error.to_string());
            return ExitCode::FAILURE;
        }
    };

    let result = match cli::parse() {
        Command::New(args) => new::handle(args, &cwd),
        Command::Generate(args) => generate::handle(args, &cwd),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            output::error(error.to_string());
            ExitCode::FAILURE
        }
    }
}
