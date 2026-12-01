use std::path::{Path, PathBuf};

use clap::Args;

use crate::error::{CliError, Result};
use crate::generate::new::{Layout, NewOptions};
use crate::output;
use crate::project::ProjectKind;
use crate::project::name::Name;

#[derive(Debug, Args)]
pub struct NewArgs {
    /// Directory to create. Use `.` for the current directory.
    pub name: String,

    /// Application type: web, socketio, grpc, events or jobs.
    #[arg(long, value_enum)]
    pub kind: Option<ProjectKind>,

    /// Use a flat layout with a single controller in `main.rs`.
    #[arg(long, conflicts_with = "module")]
    pub flat: bool,

    /// Create the project with a full module under `src/<name>`.
    #[arg(long, value_name = "NAME", conflicts_with = "flat")]
    pub module: Option<String>,

    /// Controller kind of the module.
    #[arg(long, value_enum, requires = "module")]
    pub controller: Option<ProjectKind>,

    /// Do not initialize a git repository.
    #[arg(long)]
    pub no_git: bool,

    /// Accept the defaults and skip the prompts.
    #[arg(long, short)]
    pub yes: bool,
}

pub fn handle(args: NewArgs, cwd: &Path) -> Result<()> {
    let prompted = needs_prompts(&args);

    if prompted {
        cliclack::intro("Sword")?;
    }

    let kind = resolve_kind(&args)?;
    let layout = resolve_layout(&args)?;

    if prompted {
        cliclack::outro("Creating the project")?;
    }

    let (root, target) = resolve_target(&args.name, cwd)?;

    if root.exists() {
        return Err(CliError::TargetExists { path: root });
    }

    let options = NewOptions {
        root: root.clone(),
        name: Name::parse(&target)?,
        kind,
        layout,
        controller: args.controller.unwrap_or(kind),
    };

    crate::generate::new::run(&options)?;

    if !args.no_git {
        init_git(&root)?;
    }

    output::success(format!("Created {}", root.display()));

    Ok(())
}

fn resolve_kind(args: &NewArgs) -> Result<ProjectKind> {
    if let Some(kind) = args.kind {
        return Ok(kind);
    }

    if args.yes {
        return Ok(ProjectKind::Web);
    }

    let kind = cliclack::select("Application type")
        .item(ProjectKind::Web, "web", "HTTP server with controllers")
        .item(
            ProjectKind::SocketIo,
            "socketio",
            "Socket.IO server with controllers",
        )
        .item(ProjectKind::Grpc, "grpc", "gRPC service over protobuf")
        .item(ProjectKind::Events, "events", "event bus with handlers")
        .item(ProjectKind::Jobs, "jobs", "background job worker")
        .interact()
        .map_err(CliError::Prompt)?;

    Ok(kind)
}

fn resolve_layout(args: &NewArgs) -> Result<Layout> {
    if args.flat {
        return Ok(Layout::Flat);
    }

    if let Some(name) = &args.module {
        return Ok(Layout::Module(Name::parse(name)?));
    }

    if args.yes {
        return Ok(Layout::Flat);
    }

    let layout = cliclack::select("Layout")
        .item("flat", "flat", "a single controller in main.rs")
        .item("module", "module", "a full module under src/<name>")
        .interact()
        .map_err(CliError::Prompt)?;

    if layout == "flat" {
        return Ok(Layout::Flat);
    }

    let name: String = cliclack::input("Module name")
        .placeholder("app")
        .default_input("app")
        .interact()
        .map_err(CliError::Prompt)?;

    Ok(Layout::Module(Name::parse(&name)?))
}

fn needs_prompts(args: &NewArgs) -> bool {
    !args.yes && (args.kind.is_none() || (!args.flat && args.module.is_none()))
}

fn resolve_target(name: &str, cwd: &Path) -> Result<(PathBuf, String)> {
    if name == "." {
        let Some(directory) = cwd.file_name().and_then(|value| value.to_str()) else {
            return Err(CliError::InvalidName {
                name: name.to_string(),
                reason: "the current directory has no name".to_string(),
            });
        };

        return Ok((cwd.to_path_buf(), directory.to_string()));
    }

    Ok((cwd.join(name), name.to_string()))
}

fn init_git(root: &Path) -> Result<()> {
    duct::cmd("git", ["init"])
        .dir(root)
        .stdout_null()
        .stderr_null()
        .run()
        .map_err(|source| CliError::Run {
            program: "git".to_string(),
            source,
        })?;

    Ok(())
}
