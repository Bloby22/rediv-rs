//! Project initialization command.

use std::path::Path;

use crate::error::Result;

pub fn execute(_path: &Path, _template: &str) -> Result<()> {
    if !crate::cli::templates::template_names().contains(&_template) {
        return Err(crate::error::Error::new(format!(
            "unknown template: {_template}"
        )));
    }
    std::fs::create_dir_all(_path)?;
    let name = _path
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .unwrap_or("rediv-app")
        .replace('-', "_");
    let files = [
        (
            "rediv.toml",
            format!("name = \"{name}\"\nentry = \"src/main.rsx\"\n"),
        ),
        (
            "Cargo.toml",
            format!(
                "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n"
            ),
        ),
        (
            "src/main.rs",
            "fn main() {\n    println!(\"Hello, Rediv!\");\n}\n".to_owned(),
        ),
        (
            "src/main.rsx",
            "fn main() {\n    let _app = <main><h1>Hello, Rediv!</h1></main>;\n}\n".to_owned(),
        ),
        (
            "public/index.html",
            "<!doctype html>\n<html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"></head><body><div id=\"root\"></div></body></html>\n".to_owned(),
        ),
    ];
    for (relative, contents) in files {
        let destination = _path.join(relative);
        if destination.exists() {
            return Err(crate::error::Error::new(format!(
                "refusing to overwrite {}",
                destination.display()
            )));
        }
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(destination, contents)?;
    }
    Ok(())
}
