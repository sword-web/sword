use std::path::PathBuf;

use serde_json::{Value, json};

use crate::error::{CliError, Result};
use crate::generate::{edit, edit_file, provision, write_template};
use crate::project::Project;
use crate::project::ProjectKind;
use crate::project::name::Name;
use crate::project::template::TemplateCatalog;
use crate::project::tree::Tree;

pub struct ControllerPlan {
    pub kind: ProjectKind,
    pub to: PathBuf,
    pub controller_type: String,
    pub module: String,
    pub name: Name,
    pub path: String,
    pub proto: Option<PathBuf>,
    pub welcome: bool,
    pub project_name: String,
    pub has_service: bool,
    pub service_type: String,
}

/// Writes the example controller of a new project.
pub fn welcome(
    catalog: &TemplateCatalog,
    tree: &mut Tree,
    project: &Project,
    kind: ProjectKind,
) -> Result<()> {
    let name = Name::parse(&project.name)?;
    let plan = ControllerPlan {
        kind,
        to: PathBuf::from("src/controller.rs"),
        controller_type: "AppController".to_string(),
        module: name.snake().to_string(),
        name,
        path: "/".to_string(),
        proto: None,
        welcome: true,
        project_name: project.name.clone(),
        has_service: false,
        service_type: String::new(),
    };

    write(catalog, tree, project, &plan)
}

/// Writes the controller of a module scaffold.
pub fn scaffold(
    catalog: &TemplateCatalog,
    tree: &mut Tree,
    project: &Project,
    module: &Name,
    kind: ProjectKind,
    proto: Option<PathBuf>,
) -> Result<()> {
    let plan = ControllerPlan {
        kind,
        to: PathBuf::from(format!("src/{}/controller.rs", module.snake())),
        controller_type: format!("{}Controller", module.pascal()),
        module: module.snake().to_string(),
        name: module.clone(),
        path: format!("/{}", module.snake()),
        proto,
        welcome: false,
        project_name: project.name.clone(),
        has_service: true,
        service_type: format!("{}Service", module.pascal()),
    };

    write(catalog, tree, project, &plan)
}

/// Writes a controller inside an existing module and wires it.
pub fn generate(
    catalog: &TemplateCatalog,
    tree: &mut Tree,
    project: &Project,
    module: &Name,
    name: &Name,
    kind: ProjectKind,
    proto: Option<PathBuf>,
) -> Result<()> {
    let module_file = project.module_file(module)?;
    let controller_type = format!("{}Controller", name.pascal());
    let has_service = project.module_dir(module).join("service.rs").exists();

    let plan = ControllerPlan {
        kind,
        to: PathBuf::from(format!("src/{}/{}.rs", module.snake(), name.snake())),
        controller_type: controller_type.clone(),
        module: module.snake().to_string(),
        name: name.clone(),
        path: format!("/{}/{}", module.snake(), name.snake()),
        proto,
        welcome: false,
        project_name: project.name.clone(),
        has_service,
        service_type: format!("{}Service", module.pascal()),
    };

    write(catalog, tree, project, &plan)?;

    edit_file(tree, &module_file, |source| {
        edit::declare_module(source, name.snake())
    })?;

    edit_file(tree, &module_file, |source| {
        edit::import(
            source,
            name.snake(),
            &controller_type,
            edit::Visibility::Private,
        )
    })?;

    edit_file(tree, &module_file, |source| {
        edit::register(
            source,
            edit::Registry::Controllers,
            &format!("controllers.register::<{controller_type}>();"),
        )
    })
}

fn write(
    catalog: &TemplateCatalog,
    tree: &mut Tree,
    project: &Project,
    plan: &ControllerPlan,
) -> Result<()> {
    provision::controller(catalog, tree, project, plan.kind)?;

    if matches!(plan.kind, ProjectKind::Grpc) && !plan.welcome {
        write_proto(catalog, tree, project, plan)?;
    }

    write_template(
        catalog,
        tree,
        &project.root,
        &format!("controllers/{}.rs", plan.kind.as_str()),
        &context(plan),
    )
}

fn write_proto(
    catalog: &TemplateCatalog,
    tree: &mut Tree,
    project: &Project,
    plan: &ControllerPlan,
) -> Result<()> {
    let path = plan
        .proto
        .clone()
        .unwrap_or_else(|| PathBuf::from(format!("config/proto/{}.proto", plan.name.snake())));
    let target = project.root.join(&path);

    if tree.exists(&target) {
        return Err(CliError::TargetExists { path: target });
    }

    let service = plan.name.pascal();
    let entity = plan.name.singular_pascal();
    let entity = if entity == service {
        format!("{entity}Item")
    } else {
        entity
    };

    let context = json!({
        "proto": path,
        "package": plan.name.snake(),
        "service": service,
        "entity": entity,
    });

    write_template(
        catalog,
        tree,
        &project.root,
        "controllers/grpc.proto",
        &context,
    )
}

fn context(plan: &ControllerPlan) -> Value {
    match plan.kind {
        ProjectKind::Web => web_context(plan),
        ProjectKind::SocketIo => socketio_context(plan),
        ProjectKind::Events => events_context(plan),
        ProjectKind::Jobs => jobs_context(plan),
        ProjectKind::Grpc => grpc_context(plan),
    }
}

fn web_context(plan: &ControllerPlan) -> Value {
    let handlers = if plan.welcome {
        json!([{
            "name": "hello",
            "verb": "get",
            "path": "/",
            "request": false,
            "body": format!(
                "Ok(JsonResponse::Ok().message(\"Hello from {}!\"))",
                plan.project_name
            ),
        }])
    } else {
        json!([
            {"name": "index", "verb": "get", "path": "/", "request": true, "body": "todo!()"},
            {"name": "show", "verb": "get", "path": "/{id}", "request": true, "body": "todo!()"},
            {"name": "create", "verb": "post", "path": "/", "request": true, "body": "todo!()"},
            {"name": "update", "verb": "put", "path": "/{id}", "request": true, "body": "todo!()"},
            {"name": "delete", "verb": "delete", "path": "/{id}", "request": true, "body": "todo!()"},
        ])
    };

    json!({
        "to": plan.to,
        "controller_type": plan.controller_type,
        "path": plan.path,
        "handlers": handlers,
        "has_service": plan.has_service,
        "service_type": plan.service_type,
    })
}

fn socketio_context(plan: &ControllerPlan) -> Value {
    let handlers = if plan.welcome {
        json!([{
            "name": "on_connect",
            "event": "connection",
            "body": format!(
                "socket.emit(\"welcome\", &\"Welcome to {}!\").ok();",
                plan.project_name
            ),
        }])
    } else {
        json!([{
            "name": "on_connect",
            "event": "connection",
            "body": "todo!()",
        }])
    };

    json!({
        "to": plan.to,
        "controller_type": plan.controller_type,
        "path": plan.path,
        "handlers": handlers,
        "has_service": plan.has_service,
        "service_type": plan.service_type,
    })
}

fn events_context(plan: &ControllerPlan) -> Value {
    let key = if plan.welcome {
        "app.started".to_string()
    } else if plan.name.snake() == plan.module {
        format!("{}.event", plan.module)
    } else {
        format!("{}.{}", plan.module, plan.name.snake())
    };

    let event_type = if plan.welcome {
        "AppEvent".to_string()
    } else {
        format!(
            "{}Event",
            plan.controller_type.trim_end_matches("Controller")
        )
    };

    json!({
        "to": plan.to,
        "controller_type": plan.controller_type,
        "local_event": !plan.welcome,
        "event_type": event_type,
        "event_import": if plan.welcome { "crate::event::AppEvent" } else { "" },
        "event_key": key,
        "handlers": [{"name": "on_event", "key": key, "body": "Ok(())"}],
        "has_service": plan.has_service,
        "service_type": plan.service_type,
    })
}

fn jobs_context(plan: &ControllerPlan) -> Value {
    let handlers = if plan.welcome {
        json!([
            {
                "name": "every_minute",
                "schedule": "cron",
                "value": "\"0 * * * * *\"",
                "body": "println!(\"cron job ran\");",
            },
            {
                "name": "heartbeat",
                "schedule": "repeated",
                "value": "Duration::from_secs(30)",
                "body": "println!(\"heartbeat\");",
            },
            {
                "name": "warmup",
                "schedule": "once",
                "value": "Duration::from_secs(10)",
                "body": "println!(\"warmup\");",
            },
        ])
    } else {
        json!([{
            "name": "every_minute",
            "schedule": "cron",
            "value": "\"0 * * * * *\"",
            "body": "todo!()",
        }])
    };

    json!({
        "to": plan.to,
        "controller_type": plan.controller_type,
        "handlers": handlers,
        "has_service": plan.has_service,
        "service_type": plan.service_type,
    })
}

fn grpc_context(plan: &ControllerPlan) -> Value {
    if plan.welcome {
        return json!({
            "to": plan.to,
            "controller_type": plan.controller_type,
            "local_proto": false,
            "package": "hello",
            "service": "Hello",
            "methods": [{"name": "say_hello", "request": "HelloRequest", "reply": "HelloReply"}],
            "has_service": plan.has_service,
            "service_type": plan.service_type,
        });
    }

    json!({
        "to": plan.to,
        "controller_type": plan.controller_type,
        "local_proto": true,
        "package": plan.name.snake(),
        "server_module": format!("{}_server", plan.name.snake()),
        "service": plan.name.pascal(),
        "has_service": plan.has_service,
        "service_type": plan.service_type,
        "methods": [
            {"name": "list", "request": "ListRequest", "reply": "ListReply"},
            {"name": "get", "request": "GetRequest", "reply": "GetReply"},
            {"name": "create", "request": "CreateRequest", "reply": "CreateReply"},
            {"name": "update", "request": "UpdateRequest", "reply": "UpdateReply"},
            {"name": "delete", "request": "DeleteRequest", "reply": "DeleteReply"},
        ],
    })
}
