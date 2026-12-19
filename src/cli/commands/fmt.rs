//! Source formatting command.

use std::path::Path;

use crate::error::Result;

pub fn execute(_path: &Path) -> Result<()> {
    let status = std::process::Command::new("cargo")
        .args(["fmt", "--all"])
        .current_dir(_path)
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(crate::error::Error::new("cargo fmt failed"))
    }
}
