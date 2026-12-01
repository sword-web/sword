use serde_json::json;

use crate::error::Result;
use crate::generate::{edit, edit_file, write_template};
use crate::project::Project;
use crate::project::name::Name;
use crate::project::template::TemplateCatalog;
use crate::project::tree::Tree;

pub fn generate(
    catalog: &TemplateCatalog,
    tree: &mut Tree,
    project: &Project,
    module: &Name,
    name: &Name,
) -> Result<()> {
    let module_file = project.module_file(module)?;
    let component_type = name.pascal();

    let context = json!({
        "module": module.snake(),
        "name": name.snake(),
        "component_type": component_type,
    });

    write_template(
        catalog,
        tree,
        &project.root,
        "components/component.rs",
        &context,
    )?;

    edit_file(tree, &module_file, |source| {
        edit::declare_module(source, name.snake())
    })?;

    edit_file(tree, &module_file, |source| {
        edit::import(
            source,
            name.snake(),
            component_type,
            edit::Visibility::Public,
        )
    })?;

    edit_file(tree, &module_file, |source| {
        edit::register(
            source,
            edit::Registry::Components,
            &format!("components.register::<{component_type}>();"),
        )
    })
}
