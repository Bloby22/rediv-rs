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
        args::Command::Help { topic } => {
            print!("{}", args::help_text(topic.as_deref()));
            Ok(())
        }
        args::Command::Version => {
            println!("rediv {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        args::Command::Init { path, template } => commands::init::execute(&path, &template),
        args::Command::Doctor => commands::doctor::execute(),
        args::Command::Fmt => commands::fmt::execute(&current),
        args::Command::Serve {
            path,
            options,
            watch,
            preview,
        } => commands::serve::execute(&current, path.as_deref(), &options, watch, preview),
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
        args::Command::Build { options } => {
            // `rediv build examples/vj-scut` builds that project from
            // anywhere; without a path the project is discovered from
            // the current directory like the other commands.
            let start = match &options.path {
                Some(path) if path.is_absolute() => path.clone(),
                Some(path) => current.join(path),
                None => current.clone(),
            };
            if options.path.is_some() && !start.is_dir() {
                return Err(crate::error::Error::new(format!(
                    "cannot build {}: not a directory",
                    start.display()
                )));
            }
            let project = project::Project::discover(&start)
                .ok_or_else(|| crate::error::Error::new("could not find a Rediv project"))?;
            commands::build::execute_with_options(&project, &options).map(|_| ())
        }
        command => {
            let project = project::Project::discover(&current)
                .ok_or_else(|| crate::error::Error::new("could not find a Rediv project"))?;
            match command {
                args::Command::Build { .. } => Err(crate::error::Error::new(
                    "command dispatch reached an invalid state",
                )),
                args::Command::Dev { options, no_build } => {
                    commands::dev::execute(&project, &options, no_build)
                }
                args::Command::Check => commands::check::execute(&project),
                args::Command::Clean => commands::clean::execute(&project),
                args::Command::Help { .. }
                | args::Command::Version
                | args::Command::Init { .. }
                | args::Command::Serve { .. }
                | args::Command::Fmt
                | args::Command::Doctor
                | args::Command::Tauri { .. } => Err(crate::error::Error::new(
                    "command dispatch reached an invalid state",
                )),
            }
        }
    }
}
