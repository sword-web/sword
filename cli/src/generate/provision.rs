use std::path::Path;

use serde_json::json;
use toml_edit::{Array, DocumentMut, Item, Table, value};

use crate::error::{CliError, Result};
use crate::project::Project;
use crate::project::ProjectKind;
use crate::project::template::TemplateCatalog;
use crate::project::tree::Tree;

/// Adds the feature, configuration and build support a controller kind needs.
pub fn controller(
    catalog: &TemplateCatalog,
    tree: &mut Tree,
    project: &Project,
    kind: ProjectKind,
) -> Result<()> {
    features(tree, project, kind)?;
    config(tree, project, kind)?;

    if matches!(kind, ProjectKind::Grpc) {
        build(catalog, tree, project)?;
    }

    Ok(())
}

fn features(tree: &mut Tree, project: &Project, kind: ProjectKind) -> Result<()> {
    let path = project.root.join("Cargo.toml");
    let source = tree.read(&path)?;
    let mut document: DocumentMut = source.parse().map_err(|source| CliError::Toml {
        path: path.clone(),
        source,
    })?;

    let dependencies =
        document["dependencies"]
            .as_table_mut()
            .ok_or_else(|| CliError::Manifest {
                path: path.clone(),
                reason: "missing `[dependencies]`".to_string(),
            })?;

    {
        let sword = dependencies
            .get_mut("sword")
            .ok_or_else(|| CliError::Manifest {
                path: path.clone(),
                reason: "missing the `sword` dependency".to_string(),
            })?;

        let features = sword_features(sword).ok_or_else(|| CliError::Manifest {
            path: path.clone(),
            reason: "the `sword` dependency has no `features` list".to_string(),
        })?;

        for feature in kind.features() {
            if !features
                .iter()
                .any(|current| current.as_str() == Some(feature))
            {
                features.push(*feature);
            }
        }
    }

    if matches!(kind, ProjectKind::Grpc) {
        grpc_dependencies(&mut document, &path)?;
    }

    tree.write(path, document.to_string());

    Ok(())
}

fn grpc_dependencies(document: &mut DocumentMut, manifest: &Path) -> Result<()> {
    let dependencies =
        document["dependencies"]
            .as_table_mut()
            .ok_or_else(|| CliError::Manifest {
                path: manifest.to_path_buf(),
                reason: "missing `[dependencies]`".to_string(),
            })?;

    for (name, version) in [
        ("tonic", "0.14"),
        ("tonic-prost", "0.14"),
        ("prost", "0.14"),
    ] {
        if !dependencies.contains_key(name) {
            dependencies.insert(name, value(version));
        }
    }

    let build = document
        .as_table_mut()
        .entry("build-dependencies")
        .or_insert(Item::Table(Table::new()))
        .as_table_mut()
        .ok_or_else(|| CliError::Manifest {
            path: manifest.to_path_buf(),
            reason: "`build-dependencies` is not a table".to_string(),
        })?;

    if !build.contains_key("tonic-prost-build") {
        build.insert("tonic-prost-build", value("0.14"));
    }

    Ok(())
}

fn sword_features(sword: &mut Item) -> Option<&mut Array> {
    match sword {
        Item::Value(value) => value
            .as_inline_table_mut()?
            .get_mut("features")?
            .as_array_mut(),
        Item::Table(table) => match table.get_mut("features")? {
            Item::Value(value) => value.as_array_mut(),
            _ => None,
        },
        _ => None,
    }
}

fn config(tree: &mut Tree, project: &Project, kind: ProjectKind) -> Result<()> {
    let path = project.root.join("config/config.toml");
    let source = tree.read(&path)?;
    let mut document: DocumentMut = source.parse().map_err(|source| CliError::Toml {
        path: path.clone(),
        source,
    })?;

    match kind {
        ProjectKind::Web => {
            section(
                &mut document,
                &path,
                &["web"],
                &[("host", value("127.0.0.1")), ("port", value(8080))],
            )?;
        }
        ProjectKind::SocketIo => {
            section(
                &mut document,
                &path,
                &["web"],
                &[("host", value("127.0.0.1")), ("port", value(8080))],
            )?;
            section(
                &mut document,
                &path,
                &["socketio"],
                &[("parser", value("common"))],
            )?;
        }
        ProjectKind::Grpc => {
            section(
                &mut document,
                &path,
                &["grpc"],
                &[("host", value("127.0.0.1")), ("port", value(50051))],
            )?;
        }
        ProjectKind::Events => {
            section(
                &mut document,
                &path,
                &["events", "memory"],
                &[("buffer_size", value(1024))],
            )?;
        }
        ProjectKind::Jobs => {}
    }

    tree.write(path, document.to_string());

    Ok(())
}

fn section(
    document: &mut DocumentMut,
    config: &Path,
    keys: &[&str],
    values: &[(&str, Item)],
) -> Result<()> {
    let mut table: &mut Table = document.as_table_mut();

    for key in keys {
        table = table
            .entry(key)
            .or_insert(Item::Table(Table::new()))
            .as_table_mut()
            .ok_or_else(|| CliError::Manifest {
                path: config.to_path_buf(),
                reason: format!("`{key}` is not a table"),
            })?;
    }

    for (key, value) in values {
        if !table.contains_key(key) {
            table.insert(key, value.clone());
        }
    }

    Ok(())
}

fn build(catalog: &TemplateCatalog, tree: &mut Tree, project: &Project) -> Result<()> {
    let path = project.root.join("build.rs");

    if tree.exists(&path) {
        let source = tree.read(&path)?;

        if source.contains("read_dir(\"config/proto\")") {
            return Ok(());
        }

        if source.contains("compile_protos(&[\"config/proto/hello.proto\"]") {
            let file = catalog.file("project/grpc/build.rs", &json!({}))?;

            tree.write(path, file.contents);

            return Ok(());
        }

        return Err(CliError::GrpcBuild { path });
    }

    let file = catalog.file("project/grpc/build.rs", &json!({}))?;
    tree.write(path, file.contents);

    Ok(())
}
