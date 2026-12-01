use clap::{Parser, Subcommand};

use crate::commands::generate::GenerateArgs;
use crate::commands::new::NewArgs;

/// Command line arguments.
#[derive(Debug, Parser)]
#[command(
    name = "sword",
    version,
    about = "Create Sword projects and generate code inside them"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

/// Subcommands exposed by the CLI.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Create a new Sword project.
    New(NewArgs),
    /// Generate code inside an existing project.
    Generate(GenerateArgs),
}

pub fn parse() -> Command {
    Cli::parse().command
}
