use std::path::PathBuf;

use serde_json::{Value, json};

use crate::error::Result;
use crate::generate::controller;
use crate::generate::write_template;
use crate::project::Project;
use crate::project::ProjectKind;
use crate::project::name::Name;
use crate::project::template::TemplateCatalog;
use crate::project::tree::Tree;

/// The starting layout of a project.
#[derive(Debug)]
pub enum Layout {
    Flat,
    Module(Name),
}

/// The resolved options of the `new` command.
#[derive(Debug)]
pub struct NewOptions {
    pub root: PathBuf,
    pub name: Name,
    pub kind: ProjectKind,
    pub layout: Layout,
    pub controller: ProjectKind,
}

/// Creates the project and commits it as a single tree.
pub fn run(options: &NewOptions) -> Result<()> {
    let catalog = TemplateCatalog::new();
    let mut tree = Tree::new();
    let project = Project::new(
        options.root.clone(),
        options.name.kebab().to_string(),
        options.kind,
    );

    let context = json!({
        "crate_name": options.name.kebab(),
        "project_name": options.name.kebab(),
        "project_type": options.kind.as_str(),
        "sword_version": env!("CARGO_PKG_VERSION"),
        "features": options.kind.features(),
    });

    write_project(&catalog, &mut tree, options, &context, &options.layout)?;
    write_shared(&catalog, &mut tree, options)?;

    match &options.layout {
        Layout::Flat => write_flat(&catalog, &mut tree, options, &context)?,
        Layout::Module(module) => {
            write_template(
                &catalog,
                &mut tree,
                &options.root,
                "project/main/empty.rs",
                &json!({}),
            )?;
            super::module::create(
                &catalog,
                &mut tree,
                &project,
                module,
                options.controller,
                None,
            )?;
        }
    }

    tree.commit()
}

fn write_project(
    catalog: &TemplateCatalog,
    tree: &mut Tree,
    options: &NewOptions,
    context: &Value,
    layout: &Layout,
) -> Result<()> {
    for template in ["project/Cargo.toml", "project/gitignore"] {
        write_template(catalog, tree, &options.root, template, context)?;
    }

    write_template(
        catalog,
        tree,
        &options.root,
        &format!("project/config/{}.toml", options.kind.as_str()),
        context,
    )?;

    if matches!(options.kind, ProjectKind::Grpc) {
        write_template(
            catalog,
            tree,
            &options.root,
            "project/grpc/build.rs",
            context,
        )?;

        if matches!(layout, Layout::Flat) {
            write_template(
                catalog,
                tree,
                &options.root,
                "project/grpc/hello.proto",
                context,
            )?;
        }
    }

    if matches!(options.kind, ProjectKind::Events) && matches!(layout, Layout::Flat) {
        write_template(
            catalog,
            tree,
            &options.root,
            "project/events/event.rs",
            context,
        )?;
    }

    Ok(())
}

fn write_shared(catalog: &TemplateCatalog, tree: &mut Tree, options: &NewOptions) -> Result<()> {
    let errors = matches!(
        options.kind,
        ProjectKind::Web | ProjectKind::SocketIo | ProjectKind::Grpc
    );
    let http = matches!(options.kind, ProjectKind::Web | ProjectKind::SocketIo);
    let grpc = matches!(options.kind, ProjectKind::Grpc);
    let context = json!({
        "errors": errors,
        "http": http,
        "grpc": grpc,
    });

    write_template(catalog, tree, &options.root, "shared/mod.rs", &context)?;

    if errors {
        write_template(catalog, tree, &options.root, "shared/errors.rs", &context)?;
    }

    Ok(())
}

fn write_flat(
    catalog: &TemplateCatalog,
    tree: &mut Tree,
    options: &NewOptions,
    context: &Value,
) -> Result<()> {
    let main = match options.kind {
        ProjectKind::Grpc => "project/main/grpc.rs",
        ProjectKind::Events => "project/main/events.rs",
        _ => "project/main/flat.rs",
    };

    write_template(catalog, tree, &options.root, main, context)?;

    let project = Project::new(
        options.root.clone(),
        options.name.kebab().to_string(),
        options.kind,
    );

    controller::welcome(catalog, tree, &project, options.kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options(root: PathBuf, layout: Layout) -> NewOptions {
        NewOptions {
            root,
            name: Name::parse("demo").unwrap(),
            kind: ProjectKind::Web,
            layout,
            controller: ProjectKind::Web,
        }
    }

    #[test]
    fn creates_a_flat_web_project() {
        let dir = tempfile::tempdir().unwrap();
        let options = options(dir.path().join("demo"), Layout::Flat);

        run(&options).unwrap();

        assert!(options.root.join("Cargo.toml").is_file());
        assert!(options.root.join("src/main.rs").is_file());
        assert!(options.root.join("src/controller.rs").is_file());
        assert!(options.root.join("config/config.toml").is_file());
        assert!(options.root.join("src/shared/mod.rs").is_file());
        assert!(options.root.join("src/shared/errors.rs").is_file());
    }

    #[test]
    fn creates_a_module_project() {
        let dir = tempfile::tempdir().unwrap();
        let options = options(
            dir.path().join("demo"),
            Layout::Module(Name::parse("users").unwrap()),
        );

        run(&options).unwrap();

        assert!(options.root.join("src/users/mod.rs").is_file());
        assert!(options.root.join("src/users/entity.rs").is_file());

        let main = std::fs::read_to_string(options.root.join("src/main.rs")).unwrap();

        assert!(main.contains("mod users;"));
        assert!(main.contains("mod shared;"));
        assert!(main.contains(".with_module::<users::UsersModule>()"));
        assert!(main.contains(".with_module::<SharedModule>()"));
        assert!(options.root.join("src/shared/errors.rs").is_file());
    }
}
