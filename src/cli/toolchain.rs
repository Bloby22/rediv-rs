//! Required native and WASM toolchain checks.

use crate::error::Result;

pub fn ensure_wasm_target() -> Result<()> {
    let output = std::process::Command::new("rustup")
        .args(["target", "list", "--installed"])
        .output()?;
    if !output.status.success() {
        return Err(crate::error::Error::new("rustup target query failed"));
    }
    let targets = String::from_utf8_lossy(&output.stdout);
    if targets
        .lines()
        .any(|target| target == "wasm32-unknown-unknown")
    {
        Ok(())
    } else {
        Err(crate::error::Error::new(
            "missing wasm32-unknown-unknown target; run `rustup target add wasm32-unknown-unknown`",
        ))
    }
}

pub fn ensure_bindgen() -> Result<()> {
    let status = std::process::Command::new("wasm-bindgen")
        .arg("--version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    match status {
        Ok(status) if status.success() => Ok(()),
        _ => Err(crate::error::Error::new(
            "wasm-bindgen-cli was not found on PATH; install it with `cargo install wasm-bindgen-cli`",
        )),
    }
}

pub fn ensure_wasm_opt() -> Result<()> {
    let status = std::process::Command::new("wasm-opt")
        .arg("--version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    match status {
        Ok(status) if status.success() => Ok(()),
        _ => Err(crate::error::Error::new(
            "wasm-opt was not found on PATH; install Binaryen or drop --wasm-opt",
        )),
    }
}
