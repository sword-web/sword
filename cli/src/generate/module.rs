use std::path::PathBuf;

use serde_json::json;

use crate::error::{CliError, Result};
use crate::generate::{controller, edit, edit_file, write_template};
use crate::project::Project;
use crate::project::ProjectKind;
use crate::project::name::Name;
use crate::project::template::TemplateCatalog;
use crate::project::tree::Tree;

/// Writes the module files and registers the module in `main.rs`.
pub fn create(
    catalog: &TemplateCatalog,
    tree: &mut Tree,
    project: &Project,
    name: &Name,
    kind: ProjectKind,
    proto: Option<PathBuf>,
) -> Result<()> {
    let module_dir = project.module_dir(name);

    if tree.exists(&module_dir.join("mod.rs")) {
        return Err(CliError::TargetExists { path: module_dir });
    }

    let errors = matches!(
        project.kind,
        ProjectKind::Web | ProjectKind::SocketIo | ProjectKind::Grpc
    );
    let http = matches!(project.kind, ProjectKind::Web | ProjectKind::SocketIo);
    let grpc = matches!(project.kind, ProjectKind::Grpc);
    let error_type = format!("{}Error", name.pascal());

    let context = json!({
        "module": name.snake(),
        "module_type": format!("{}Module", name.pascal()),
        "controller_type": format!("{}Controller", name.pascal()),
        "service_type": format!("{}Service", name.pascal()),
        "repository_type": format!("{}Repository", name.pascal()),
        "entity_type": name.singular_pascal(),
        "entity_snake": name.singular_snake(),
        "error_type": error_type,
        "errors": errors,
        "http": http,
        "grpc": grpc,
        "path": format!("/{}", name.snake()),
    });

    for template in [
        "modules/mod.rs",
        "modules/entity.rs",
        "modules/repository.rs",
        "modules/service.rs",
    ] {
        write_template(catalog, tree, &project.root, template, &context)?;
    }

    if errors {
        write_template(catalog, tree, &project.root, "modules/errors.rs", &context)?;

        let transparent = if http {
            "http(transparent)"
        } else {
            "grpc(transparent)"
        };
        let variant = format!(
            "#[{transparent}]\n#[error(transparent)]\n{}(#[from] crate::{}::{}),",
            name.pascal(),
            name.snake(),
            error_type
        );
        let error_file = project.root.join("src/shared/errors.rs");

        edit_file(tree, &error_file, |source| {
            edit::add_variant(source, "AppError", &variant)
        })?;
    }

    controller::scaffold(catalog, tree, project, name, kind, proto)?;

    edit_file(tree, &project.main_file(), |source| {
        edit::declare_module(source, name.snake())
    })?;

    edit_file(tree, &project.main_file(), |source| {
        edit::register_module(
            source,
            &format!("{}::{}Module", name.snake(), name.pascal()),
        )
    })
}
