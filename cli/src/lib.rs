//! Command line interface for creating and managing Sword projects.

pub mod cli;
pub mod commands;
pub mod error;
pub mod generate;
pub mod project;

pub mod output {
    use std::fmt::Display;

    use colored::Colorize;

    pub fn success(message: impl Display) {
        println!("{}", message.to_string().green());
    }

    pub fn error(message: impl Display) {
        eprintln!("{}", message.to_string().red());
    }
}
