//! Optional wasm-opt invocation stage.

use std::path::Path;

use crate::error::Result;

pub fn optimize(_wasm_path: &Path) -> Result<()> {
    let status = std::process::Command::new("wasm-opt")
        .arg("-Oz")
        .arg(_wasm_path)
        .arg("-o")
        .arg(_wasm_path.with_extension("optimized.wasm"))
        .status()?;
    if status.success() {
        std::fs::rename(_wasm_path.with_extension("optimized.wasm"), _wasm_path)?;
        Ok(())
    } else {
        Err(crate::error::Error::new("wasm-opt failed"))
    }
}
