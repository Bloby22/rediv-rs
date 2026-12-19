//! Cargo invocation stage.

use std::path::Path;

use crate::error::Result;

pub fn build_wasm(_project_root: &Path, _release: bool) -> Result<()> {
    let mut command = std::process::Command::new("cargo");
    command
        .args(["build", "--target", "wasm32-unknown-unknown"])
        .current_dir(_project_root);
    if _release {
        command.arg("--release");
    }
    let status = command.status()?;
    if status.success() {
        Ok(())
    } else {
        Err(crate::error::Error::new("WASM cargo build failed"))
    }
}
