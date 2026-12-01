use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::error::{CliError, Result};
use crate::project::name::Name;

pub mod name;
pub mod template;
pub mod tree;

/// The kind of project declared in the manifest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum ProjectKind {
    Web,
    #[value(name = "socketio")]
    SocketIo,
    Grpc,
    Events,
    Jobs,
}

impl ProjectKind {
    /// Parses the value stored under `project-type`.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "web" => Some(Self::Web),
            "socketio" => Some(Self::SocketIo),
            "grpc" => Some(Self::Grpc),
            "events" => Some(Self::Events),
            "jobs" => Some(Self::Jobs),
            _ => None,
        }
    }

    /// The value written under `project-type`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Web => "web",
            Self::SocketIo => "socketio",
            Self::Grpc => "grpc",
            Self::Events => "events",
            Self::Jobs => "jobs",
        }
    }

    /// The framework features a generated project enables.
    pub fn features(self) -> &'static [&'static str] {
        match self {
            Self::Web => &["web"],
            Self::SocketIo => &["socketio"],
            Self::Grpc => &["grpc"],
            Self::Events => &["events", "events-memory"],
            Self::Jobs => &["jobs"],
        }
    }
}

/// A Sword project the CLI generates into.
#[derive(Debug)]
pub struct Project {
    pub root: PathBuf,
    pub name: String,
    pub kind: ProjectKind,
}

impl Project {
    /// Builds a project from the values the `new` command already resolved.
    pub fn new(root: PathBuf, name: String, kind: ProjectKind) -> Self {
        Self { root, name, kind }
    }

    /// Walks up from `cwd` until it finds a manifest with Sword metadata.
    pub fn discover(cwd: &Path) -> Result<Self> {
        for ancestor in cwd.ancestors() {
            let manifest_path = ancestor.join("Cargo.toml");

            if !manifest_path.is_file() {
                continue;
            }

            let contents =
                std::fs::read_to_string(&manifest_path).map_err(|source| CliError::Read {
                    path: manifest_path.clone(),
                    source,
                })?;

            let manifest: Manifest =
                toml::from_str(&contents).map_err(|source| CliError::Parse {
                    path: manifest_path.clone(),
                    source,
                })?;

            let Some(package) = manifest.package else {
                continue;
            };

            let Some(sword) = package.metadata.and_then(|metadata| metadata.sword) else {
                continue;
            };

            let kind = ProjectKind::parse(&sword.project_type)
                .ok_or(CliError::UnsupportedProjectType(sword.project_type))?;

            return Ok(Self {
                root: ancestor.to_path_buf(),
                name: package.name,
                kind,
            });
        }

        Err(CliError::NotAProject {
            path: cwd.to_path_buf(),
        })
    }

    /// The source directory of the project.
    pub fn source(&self) -> PathBuf {
        self.root.join("src")
    }

    /// The entry point of the project.
    pub fn main_file(&self) -> PathBuf {
        self.source().join("main.rs")
    }

    /// The directory of a module.
    pub fn module_dir(&self, name: &Name) -> PathBuf {
        self.source().join(name.snake())
    }

    /// The `mod.rs` of a module that must already exist.
    pub fn module_file(&self, name: &Name) -> Result<PathBuf> {
        let path = self.module_dir(name).join("mod.rs");

        if !path.is_file() {
            return Err(CliError::MissingModule {
                name: name.snake().to_string(),
            });
        }

        Ok(path)
    }
}

#[derive(Debug, Deserialize)]
struct Manifest {
    package: Option<Package>,
}

#[derive(Debug, Deserialize)]
struct Package {
    name: String,
    metadata: Option<Metadata>,
}

#[derive(Debug, Deserialize)]
struct Metadata {
    sword: Option<SwordMetadata>,
}

#[derive(Debug, Deserialize)]
struct SwordMetadata {
    #[serde(rename = "project-type")]
    project_type: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_manifest(dir: &Path, contents: &str) {
        std::fs::write(dir.join("Cargo.toml"), contents).unwrap();
    }

    #[test]
    fn discovers_a_sword_project() {
        let dir = tempfile::tempdir().unwrap();

        write_manifest(
            dir.path(),
            r#"
[package]
name = "demo"
version = "0.1.0"
edition = "2024"

[package.metadata.sword]
project-type = "web"
"#,
        );

        let project = Project::discover(dir.path()).unwrap();

        assert_eq!(project.name, "demo");
        assert_eq!(project.kind, ProjectKind::Web);
        assert_eq!(project.main_file(), dir.path().join("src/main.rs"));
    }

    #[test]
    fn parses_the_supported_application_types() {
        for (value, expected) in [
            ("web", ProjectKind::Web),
            ("socketio", ProjectKind::SocketIo),
            ("grpc", ProjectKind::Grpc),
            ("events", ProjectKind::Events),
            ("jobs", ProjectKind::Jobs),
        ] {
            assert_eq!(ProjectKind::parse(value), Some(expected));
            assert_eq!(expected.as_str(), value);
        }

        assert_eq!(ProjectKind::parse("unknown"), None);
    }

    #[test]
    fn skips_manifests_without_the_metadata() {
        let dir = tempfile::tempdir().unwrap();

        write_manifest(
            dir.path(),
            r#"
[package]
name = "demo"
version = "0.1.0"
edition = "2024"
"#,
        );

        assert!(Project::discover(dir.path()).is_err());
    }
}
