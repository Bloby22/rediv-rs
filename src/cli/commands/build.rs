//! Production build command.

use crate::cli::project::Project;
use crate::error::Result;

pub fn execute(_project: &Project) -> Result<()> {
    crate::cli::toolchain::ensure_wasm_target()?;
    crate::cli::toolchain::ensure_bindgen()?;
    crate::cli::pipeline::cargo::build_wasm(&_project.root, true)?;
    let package_name = if _project.root.join("rediv.toml").is_file() {
        crate::cli::config::load(&_project.root.join("rediv.toml"))?.name
    } else {
        std::fs::read_to_string(_project.root.join("Cargo.toml"))?
            .lines()
            .find_map(|line| {
                line.trim()
                    .strip_prefix("name = ")
                    .map(|name| name.trim_matches('"').to_owned())
            })
            .ok_or_else(|| crate::error::Error::new("could not determine package name"))?
    };
    if package_name.is_empty() {
        return Err(crate::error::Error::new(
            "project configuration has an empty package name",
        ));
    }
    let wasm_name = package_name.replace('-', "_");
    let wasm_path = _project
        .root
        .join("target/wasm32-unknown-unknown/release")
        .join(format!("{wasm_name}.wasm"));
    let output = _project.root.join("dist");
    crate::cli::pipeline::bindgen::generate(&wasm_path, &output)?;
    crate::cli::pipeline::html::generate_index(&output.join("index.html"), &package_name)?;
    crate::cli::pipeline::assets::copy_assets(&_project.root.join("public"), &output)?;
    Ok(())
}
