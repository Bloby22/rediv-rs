//! RSX-to-Rust transpilation stage.

use std::path::Path;

use crate::compiler::parser;
use crate::error::{Error, Result};

pub fn transpile(input: &Path, output: &Path) -> Result<()> {
    let source = std::fs::read_to_string(input)?;
    let code = parser::transpile(&source).map_err(|diagnostic| {
        Error::new(diagnostic.render(&input.display().to_string(), &source))
    })?;
    if let Some(parent) = output.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(output, code)?;
    Ok(())
}
