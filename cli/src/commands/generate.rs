use std::path::{Path, PathBuf};

use clap::{Args, Subcommand};

use crate::error::{CliError, Result};
use crate::generate::Generator;
use crate::output;
use crate::project::Project;
use crate::project::ProjectKind;
use crate::project::name::Name;

#[derive(Debug, Args)]
pub struct GenerateArgs {
    #[command(subcommand)]
    pub command: GenerateCommand,
}

#[derive(Debug, Subcommand)]
pub enum GenerateCommand {
    /// Generate a module with its entity, repository, service and controller.
    Module(ModuleArgs),
    /// Generate a controller inside an existing module.
    Controller(ControllerArgs),
    /// Generate a provider with its configuration inside an existing module.
    Provider(ProviderArgs),
    /// Generate an injectable component inside an existing module.
    Component(ComponentArgs),
}

#[derive(Debug, Args)]
pub struct ModuleArgs {
    /// Module name.
    pub name: String,

    /// Controller kind of the module.
    #[arg(long, value_enum)]
    pub controller: Option<ProjectKind>,

    /// Path of the proto file, relative to the project.
    #[arg(long, value_name = "PATH")]
    pub proto: Option<PathBuf>,

    /// Accept the defaults and skip the prompts.
    #[arg(long, short)]
    pub yes: bool,
}

#[derive(Debug, Args)]
pub struct ControllerArgs {
    /// Module to add the controller to.
    pub module: String,
    /// Controller name.
    pub name: String,

    /// Controller kind.
    #[arg(long, value_enum)]
    pub kind: Option<ProjectKind>,

    /// Path of the proto file, relative to the project.
    #[arg(long, value_name = "PATH")]
    pub proto: Option<PathBuf>,

    /// Accept the defaults and skip the prompts.
    #[arg(long, short)]
    pub yes: bool,
}

#[derive(Debug, Args)]
pub struct ProviderArgs {
    /// Module to add the provider to.
    pub module: String,
    /// Provider name.
    pub name: String,
}

#[derive(Debug, Args)]
pub struct ComponentArgs {
    /// Module to add the component to.
    pub module: String,
    /// Component name.
    pub name: String,
}

pub fn handle(args: GenerateArgs, cwd: &Path) -> Result<()> {
    let project = Project::discover(cwd)?;
    let mut generator = Generator::open(&project);

    let message = match args.command {
        GenerateCommand::Module(args) => {
            let name = Name::parse(&args.name)?;
            let kind = resolve_kind(args.controller, project.kind, args.yes)?;
            let proto = resolve_proto_for(args.proto, &name, kind, args.yes)?;

            generator.module(&name, kind, proto)?;

            format!("Created module {}", name.snake())
        }
        GenerateCommand::Controller(args) => {
            let module = Name::parse(&args.module)?;
            let name = Name::parse(&args.name)?;
            let kind = resolve_kind(args.kind, project.kind, args.yes)?;
            let proto = resolve_proto_for(args.proto, &name, kind, args.yes)?;

            generator.controller(&module, &name, kind, proto)?;

            format!("Created controller {}Controller", name.pascal())
        }
        GenerateCommand::Provider(args) => {
            let module = Name::parse(&args.module)?;
            let name = Name::parse(&args.name)?;

            generator.provider(&module, &name)?;

            format!("Created provider {}", name.pascal())
        }
        GenerateCommand::Component(args) => {
            let module = Name::parse(&args.module)?;
            let name = Name::parse(&args.name)?;

            generator.component(&module, &name)?;

            format!("Created component {}", name.pascal())
        }
    };

    generator.commit()?;
    output::success(message);

    Ok(())
}

fn resolve_kind(
    value: Option<ProjectKind>,
    default: ProjectKind,
    yes: bool,
) -> Result<ProjectKind> {
    if let Some(kind) = value {
        return Ok(kind);
    }

    if yes {
        return Ok(default);
    }

    let kind = cliclack::select("Controller kind")
        .item(ProjectKind::Web, "web", "HTTP controller")
        .item(ProjectKind::SocketIo, "socketio", "Socket.IO controller")
        .item(ProjectKind::Grpc, "grpc", "gRPC service controller")
        .item(ProjectKind::Events, "events", "event handler")
        .item(ProjectKind::Jobs, "jobs", "background job")
        .initial_value(default)
        .interact()
        .map_err(CliError::Prompt)?;

    Ok(kind)
}

fn resolve_proto_for(
    value: Option<PathBuf>,
    name: &Name,
    kind: ProjectKind,
    yes: bool,
) -> Result<Option<PathBuf>> {
    if !matches!(kind, ProjectKind::Grpc) {
        return Ok(None);
    }

    let default = PathBuf::from(format!("config/proto/{}.proto", name.snake()));

    if let Some(path) = value {
        return Ok(Some(validate_proto(path)?));
    }

    if yes {
        return Ok(Some(default));
    }

    let input: String = cliclack::input("Proto path")
        .default_input(&default.to_string_lossy())
        .interact()
        .map_err(CliError::Prompt)?;

    Ok(Some(validate_proto(PathBuf::from(input))?))
}

fn validate_proto(path: PathBuf) -> Result<PathBuf> {
    if path.extension().and_then(|extension| extension.to_str()) != Some("proto") {
        return Err(CliError::InvalidProto { path });
    }

    Ok(path)
}
