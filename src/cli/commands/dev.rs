//! Development server command.

use crate::cli::project::Project;
use crate::error::Result;

pub fn execute(_project: &Project) -> Result<()> {
    crate::cli::commands::build::execute(_project)?;
    let server = crate::cli::server::Server {
        address: "127.0.0.1:8080".parse().map_err(|error| {
            crate::error::Error::new(format!("invalid development server address: {error}"))
        })?,
    };
    server.serve(&_project.root.join("dist"))
}
