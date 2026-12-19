//! Development environment diagnostic command.

use crate::error::Result;

pub fn execute() -> Result<()> {
    crate::cli::toolchain::ensure_wasm_target()?;
    crate::cli::toolchain::ensure_bindgen()?;
    crate::cli::ui::success("Rust WASM toolchain is ready");
    Ok(())
}
