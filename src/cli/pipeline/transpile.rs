//! RSX-to-Rust transpilation stage.

use std::path::Path;

use crate::error::Result;

pub fn transpile(_input: &Path, _output: &Path) -> Result<()> {
    let source = std::fs::read_to_string(_input)?;
    if source.contains('<') {
        return Err(crate::error::Error::new(
            "RSX transpilation is not available until the compiler parser is implemented",
        ));
    }
    if let Some(parent) = _output.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(_output, source)?;
    Ok(())
}
