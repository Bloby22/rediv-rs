//! Project validation command.

use crate::cli::project::Project;
use crate::error::Result;

pub fn execute(_project: &Project) -> Result<()> {
    crate::cli::toolchain::ensure_wasm_target()?;
    let mut command = std::process::Command::new("cargo");
    command.arg("check");
    // Template apps are browser code; a native check would skip them.
    if crate::cli::commands::build::has_rsx(&_project.root.join("src")) {
        command.args(["--target", "wasm32-unknown-unknown"]);
    }
    let status = command.current_dir(&_project.root).status()?;
    if status.success() {
        Ok(())
    } else {
        Err(crate::error::Error::new("cargo check failed"))
    }
}
