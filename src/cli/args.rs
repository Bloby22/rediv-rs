//! Command-line argument types.

use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Args {
    pub command: Command,
}

#[derive(Debug, Clone)]
pub enum Command {
    Init { path: PathBuf },
    Build,
    Dev,
    Check,
    Fmt,
    Clean,
    Doctor,
    Tauri { action: String },
}

impl Args {
    pub fn parse_from<I, S>(arguments: I) -> crate::error::Result<Self>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut arguments = arguments.into_iter().map(Into::into);
        let _program = arguments.next();
        let command = match arguments.next().as_deref() {
            Some("init") => Command::Init {
                path: arguments
                    .next()
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from(".")),
            },
            Some("build") => Command::Build,
            Some("dev") => Command::Dev,
            Some("check") => Command::Check,
            Some("fmt") => Command::Fmt,
            Some("clean") => Command::Clean,
            Some("doctor") => Command::Doctor,
            Some("tauri") => Command::Tauri {
                action: arguments.next().unwrap_or_else(|| "dev".to_owned()),
            },
            Some(other) => {
                return Err(crate::error::Error::new(format!(
                    "unknown command: {other}"
                )));
            }
            None => return Err(crate::error::Error::new("missing command")),
        };
        Ok(Self { command })
    }
}

#[cfg(test)]
mod tests {
    use super::{Args, Command};

    #[test]
    fn parses_tauri_subcommands() {
        let args = Args::parse_from(["rediv", "tauri", "build"]).expect("valid command");
        assert!(matches!(
            args.command,
            Command::Tauri { action } if action == "build"
        ));
    }

    #[test]
    fn rejects_unknown_commands() {
        assert!(Args::parse_from(["rediv", "unknown"]).is_err());
    }
}
