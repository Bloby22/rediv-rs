//! HTML entry point generation stage.

use std::path::Path;

use crate::error::Result;

pub fn generate_index(_output: &Path, _title: &str) -> Result<()> {
    if let Some(parent) = _output.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let title = _title
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;");
    let html = format!(
        "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>{title}</title></head><body><div id=\"root\"></div><script type=\"module\" src=\"/main.js\"></script></body></html>\n"
    );
    std::fs::write(_output, html)?;
    Ok(())
}
