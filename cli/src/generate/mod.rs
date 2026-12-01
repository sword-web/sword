use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::error::{CliError, Result};
use crate::generate::edit::EditError;
use crate::project::Project;
use crate::project::ProjectKind;
use crate::project::name::Name;
use crate::project::template::TemplateCatalog;
use crate::project::tree::Tree;

pub mod component;
pub mod controller;
pub mod edit;
pub mod module;
pub mod new;
pub mod provider;
pub mod provision;

/// Runs one generation over a staged tree.
pub struct Generator<'a> {
    project: &'a Project,
    templates: TemplateCatalog,
    tree: Tree,
}

impl<'a> Generator<'a> {
    pub fn open(project: &'a Project) -> Self {
        Self {
            project,
            templates: TemplateCatalog::new(),
            tree: Tree::new(),
        }
    }

    pub fn module(&mut self, name: &Name, kind: ProjectKind, proto: Option<PathBuf>) -> Result<()> {
        module::create(
            &self.templates,
            &mut self.tree,
            self.project,
            name,
            kind,
            proto,
        )
    }

    pub fn controller(
        &mut self,
        module: &Name,
        name: &Name,
        kind: ProjectKind,
        proto: Option<PathBuf>,
    ) -> Result<()> {
        controller::generate(
            &self.templates,
            &mut self.tree,
            self.project,
            module,
            name,
            kind,
            proto,
        )
    }

    pub fn provider(&mut self, module: &Name, name: &Name) -> Result<()> {
        provider::generate(&self.templates, &mut self.tree, self.project, module, name)
    }

    pub fn component(&mut self, module: &Name, name: &Name) -> Result<()> {
        component::generate(&self.templates, &mut self.tree, self.project, module, name)
    }

    pub fn commit(self) -> Result<()> {
        self.tree.commit()
    }
}

pub(crate) fn write_template(
    catalog: &TemplateCatalog,
    tree: &mut Tree,
    root: &Path,
    name: &str,
    context: &Value,
) -> Result<()> {
    let file = catalog.file(name, context)?;

    tree.write(root.join(file.to), file.contents);

    Ok(())
}

pub(crate) fn edit_file(
    tree: &mut Tree,
    path: &Path,
    edit: impl FnOnce(&str) -> std::result::Result<String, EditError>,
) -> Result<()> {
    tree.edit(path, |source| {
        edit(source).map_err(|source| CliError::Edit {
            path: path.to_path_buf(),
            source,
        })
    })
}
