//! Native command-line interface for project workflows.

pub mod args;
pub mod commands;
pub mod config;
pub mod pipeline;
pub mod project;
pub mod server;
pub mod templates;
pub mod toolchain;
pub mod ui;

pub fn run() -> crate::error::Result<()> {
    let args = args::Args::parse_from(std::env::args())?;
    let current = std::env::current_dir()?;
    match args.command {
        args::Command::Init { path } => commands::init::execute(&path, "web"),
        args::Command::Doctor => commands::doctor::execute(),
        args::Command::Fmt => commands::fmt::execute(&current),
        args::Command::Tauri { action } => {
            let project = project::Project::discover(&current)
                .ok_or_else(|| crate::error::Error::new("could not find a Rediv project"))?;
            match action.as_str() {
                "dev" => commands::tauri::dev(&project),
                "build" => commands::tauri::build(&project),
                _ => Err(crate::error::Error::new(format!(
                    "unknown tauri action: {action}"
                ))),
            }
        }
        command => {
            let project = project::Project::discover(&current)
                .ok_or_else(|| crate::error::Error::new("could not find a Rediv project"))?;
            match command {
                args::Command::Build => commands::build::execute(&project),
                args::Command::Dev => commands::dev::execute(&project),
                args::Command::Check => commands::check::execute(&project),
                args::Command::Clean => commands::clean::execute(&project),
                args::Command::Init { .. }
                | args::Command::Fmt
                | args::Command::Doctor
                | args::Command::Tauri { .. } => Err(crate::error::Error::new(
                    "command dispatch reached an invalid state",
                )),
            }
        }
    }
}
