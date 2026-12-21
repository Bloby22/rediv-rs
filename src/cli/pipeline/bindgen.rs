//! wasm-bindgen invocation stage.

use std::path::Path;

use crate::error::Result;

pub fn generate(wasm_path: &Path, output_dir: &Path, out_name: &str) -> Result<()> {
    std::fs::create_dir_all(output_dir)?;
    let output = std::process::Command::new("wasm-bindgen")
        .arg(wasm_path)
        .args(["--target", "web", "--out-dir"])
        .arg(output_dir)
        .args(["--out-name", out_name])
        .output()?;
    if output.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(crate::error::Error::new(format!(
            "wasm-bindgen failed{}",
            if stderr.trim().is_empty() {
                String::new()
            } else {
                format!(":\n{}", stderr.trim())
            }
        )))
    }
}
