//! wasm-bindgen invocation stage.

use std::path::Path;

use crate::error::Result;

pub fn generate(_wasm_path: &Path, _output_dir: &Path) -> Result<()> {
    std::fs::create_dir_all(_output_dir)?;
    let status = std::process::Command::new("wasm-bindgen")
        .arg(_wasm_path)
        .args(["--target", "web", "--out-dir"])
        .arg(_output_dir)
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(crate::error::Error::new("wasm-bindgen failed"))
    }
}
