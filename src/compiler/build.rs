//! Compiling a crate's `.rsx` files from its build script.
//!
//! ```text
//! // build.rs
//! fn main() {
//!     rediv::compiler::build::rsx();
//! }
//! ```
//!
//! The crate then includes each file where it wants the module:
//!
//! ```ignore
//! mod app {
//!     rediv::include_rsx!("app.rsx");
//! }
//! ```
//!
//! Because Cargo runs the build script, `cargo build`, `rediv build` and
//! `rediv dev` all compile the templates.

use std::path::{Path, PathBuf};

use crate::compiler::parser;

/// Compile every `.rsx` file under `src/` into `OUT_DIR`. For `build.rs`
/// only; a mistake in a template is printed and fails the build.
pub fn rsx() {
    let (Some(root), Some(out)) = (
        std::env::var_os("CARGO_MANIFEST_DIR"),
        std::env::var_os("OUT_DIR"),
    ) else {
        eprintln!("rediv::compiler::build::rsx() must be called from build.rs");
        std::process::exit(1);
    };
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=src");
    if let Err(message) = compile_dir(&Path::new(&root).join("src"), &Path::new(&out).join("rsx")) {
        eprintln!("{message}");
        std::process::exit(1);
    }
}

/// Compile every `.rsx` file under `source` to `<out>/<relative path>.rs`,
/// replacing what `out` held. Returns the files written.
pub fn compile_dir(source: &Path, out: &Path) -> Result<Vec<PathBuf>, String> {
    let io = |path: &Path, error: std::io::Error| format!("{}: {error}", path.display());
    // A deleted template must not leave its old output behind.
    if out.exists() {
        std::fs::remove_dir_all(out).map_err(|e| io(out, e))?;
    }
    let mut written = Vec::new();
    let mut errors = Vec::new();
    let mut pending = vec![source.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in std::fs::read_dir(&directory).map_err(|e| io(&directory, e))? {
            let entry = entry.map_err(|e| io(&directory, e))?;
            let path = entry.path();
            if entry.file_type().map_err(|e| io(&path, e))?.is_dir() {
                pending.push(path);
                continue;
            }
            if !path.extension().is_some_and(|e| e == "rsx") {
                continue;
            }
            let text = std::fs::read_to_string(&path).map_err(|e| io(&path, e))?;
            match parser::transpile(&text) {
                Ok(code) => {
                    let relative = path.strip_prefix(source).unwrap_or(&path);
                    let mut name = out.join(relative).into_os_string();
                    name.push(".rs");
                    let target = PathBuf::from(name);
                    if let Some(parent) = target.parent() {
                        std::fs::create_dir_all(parent).map_err(|e| io(parent, e))?;
                    }
                    std::fs::write(&target, code).map_err(|e| io(&target, e))?;
                    written.push(target);
                }
                Err(diagnostic) => {
                    errors.push(diagnostic.render(&path.display().to_string(), &text));
                }
            }
        }
    }
    if errors.is_empty() {
        written.sort();
        Ok(written)
    } else {
        errors.sort();
        Err(errors.join("\n"))
    }
}
