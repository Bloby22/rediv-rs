//! Optional wasm-opt invocation stage.

use std::path::Path;

use crate::error::Result;

pub fn optimize(wasm_path: &Path) -> Result<()> {
    let optimized = wasm_path.with_extension("optimized.wasm");
    let output = std::process::Command::new("wasm-opt")
        .arg("-Oz")
        .arg(wasm_path)
        .arg("-o")
        .arg(&optimized)
        .output()?;
    if output.status.success() {
        std::fs::rename(&optimized, wasm_path)?;
        Ok(())
    } else {
        let _ = std::fs::remove_file(&optimized);
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(crate::error::Error::new(format!(
            "wasm-opt failed{}",
            if stderr.trim().is_empty() {
                String::new()
            } else {
                format!(":\n{}", stderr.trim())
            }
        )))
    }
}
