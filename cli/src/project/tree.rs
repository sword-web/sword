use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::error::{CliError, Result};

/// Stages file changes and writes them in one step.
#[derive(Default)]
pub struct Tree {
    writes: BTreeMap<PathBuf, String>,
}

impl Tree {
    pub fn new() -> Self {
        Self::default()
    }

    /// Reads a staged file, falling back to the filesystem.
    pub fn read(&self, path: &Path) -> Result<String> {
        if let Some(contents) = self.writes.get(path) {
            return Ok(contents.clone());
        }

        std::fs::read_to_string(path).map_err(|source| CliError::Read {
            path: path.to_path_buf(),
            source,
        })
    }

    /// Whether the path exists in the tree or on disk.
    pub fn exists(&self, path: &Path) -> bool {
        self.writes.contains_key(path) || path.exists()
    }

    /// Stages `contents` for `path`.
    pub fn write(&mut self, path: PathBuf, contents: String) {
        self.writes.insert(path, contents);
    }

    /// Reads `path`, transforms it and stages the result.
    pub fn edit(
        &mut self,
        path: &Path,
        transform: impl FnOnce(&str) -> Result<String>,
    ) -> Result<()> {
        let contents = self.read(path)?;
        let updated = transform(&contents)?;

        self.write(path.to_path_buf(), updated);

        Ok(())
    }

    /// Writes every staged file, creating the parent directories.
    pub fn commit(self) -> Result<()> {
        for (path, contents) in self.writes {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|source| CliError::Write {
                    path: parent.to_path_buf(),
                    source,
                })?;
            }

            std::fs::write(&path, contents).map_err(|source| CliError::Write {
                path: path.clone(),
                source,
            })?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn staged_writes_win_over_disk() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("main.rs");
        std::fs::write(&path, "old").unwrap();

        let mut tree = Tree::new();
        tree.write(path.clone(), "new".to_string());

        assert_eq!(tree.read(&path).unwrap(), "new");
        assert!(tree.exists(&path));
    }

    #[test]
    fn edits_staged_contents() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("mod.rs");
        std::fs::write(&path, "mod a;\n").unwrap();

        let mut tree = Tree::new();
        tree.edit(&path, |source| Ok(format!("{source}mod b;\n")))
            .unwrap();

        assert_eq!(tree.read(&path).unwrap(), "mod a;\nmod b;\n");
    }

    #[test]
    fn commit_writes_and_creates_directories() {
        let dir = tempfile::tempdir().unwrap();
        let mut tree = Tree::new();

        tree.write(
            dir.path().join("src/users/mod.rs"),
            "mod user;\n".to_string(),
        );
        tree.commit().unwrap();

        assert_eq!(
            std::fs::read_to_string(dir.path().join("src/users/mod.rs")).unwrap(),
            "mod user;\n"
        );
    }
}
