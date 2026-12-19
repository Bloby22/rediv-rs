//! Project validation command.

use crate::cli::project::Project;
use crate::error::Result;

pub fn execute(_project: &Project) -> Result<()> {
    crate::cli::toolchain::ensure_wasm_target()?;
    let status = std::process::Command::new("cargo")
        .arg("check")
        .current_dir(&_project.root)
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(crate::error::Error::new("cargo check failed"))
    }
}
