use std::path::PathBuf;

use thiserror::Error;

use crate::generate::edit::EditError;

pub type Result<T> = std::result::Result<T, CliError>;

/// Errors that can stop a command.
#[derive(Debug, Error)]
pub enum CliError {
    #[error("`{name}` is not a valid name: {reason}")]
    InvalidName { name: String, reason: String },

    #[error("no Sword project found in `{path}`")]
    NotAProject { path: PathBuf },

    #[error("`{path}` already exists")]
    TargetExists { path: PathBuf },

    #[error("project type `{0}` is not supported")]
    UnsupportedProjectType(String),

    #[error("module `{name}` does not exist")]
    MissingModule { name: String },

    #[error("template `{name}` not found")]
    TemplateNotFound { name: String },

    #[error("template `{name}` is malformed: {reason}")]
    TemplateFormat { name: String, reason: String },

    #[error("failed to render `{name}`")]
    Render {
        name: String,
        #[source]
        source: tera::Error,
    },

    #[error("failed to edit `{path}`")]
    Edit {
        path: PathBuf,
        #[source]
        source: EditError,
    },

    #[error("failed to read `{path}`")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("failed to write `{path}`")]
    Write {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("failed to parse `{path}`")]
    Parse {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },

    #[error("`{path}` is not valid TOML")]
    Toml {
        path: PathBuf,
        #[source]
        source: toml_edit::TomlError,
    },

    #[error("`{path}` does not have the expected shape: {reason}")]
    Manifest { path: PathBuf, reason: String },

    #[error("`{path}` does not compile every proto file")]
    GrpcBuild { path: PathBuf },

    #[error("`{path}` is not a `.proto` file")]
    InvalidProto { path: PathBuf },

    #[error("could not read the prompt")]
    Prompt(#[from] std::io::Error),

    #[error("failed to run `{program}`")]
    Run {
        program: String,
        #[source]
        source: std::io::Error,
    },
}
