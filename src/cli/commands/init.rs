//! Project initialization command.

use std::path::Path;

use crate::error::Result;

const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");

const BUILD_RS: &str = "fn main() {
    rediv::compiler::build::rsx();
}
";

const LIB_RS: &str = r##"// The runtime only exists in the browser.
#![cfg(target_arch = "wasm32")]

use rediv::prelude::*;
use wasm_bindgen::prelude::*;

mod app {
    rediv::include_rsx!("app.rsx");
}

#[wasm_bindgen(start)]
// Not the prelude's `Result`, which carries Rediv's own error type.
pub fn start() -> std::result::Result<(), JsValue> {
    // Keep the app mounted for as long as the page lives.
    std::mem::forget(mount_component("#root", app::App)?);
    Ok(())
}
"##;

const APP_RSX: &str = r#"use rediv::prelude::*;

#[component]
pub fn App() -> Element {
    let count = use_state(|| 0_u32);
    let increment = count.clone();

    <main>
        <h1>Hello, Rediv!</h1>
        <button type="button" onclick={move |_| increment.update(|n| *n += 1)}>
            Clicked {count.get()} times
        </button>
    </main>
}
"#;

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
            format!("name = \"{name}\"\nentry = \"src/app.rsx\"\n"),
        ),
        (
            "Cargo.toml",
            format!(
                "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n\
                 [lib]\ncrate-type = [\"cdylib\", \"rlib\"]\n\n\
                 [dependencies]\nrediv = {{ git = \"{REPOSITORY}\" }}\nwasm-bindgen = \"0.2\"\n\n\
                 [build-dependencies]\nrediv = {{ git = \"{REPOSITORY}\", default-features = false, features = [\"compiler\"] }}\n\n\
                 [workspace]\n"
            ),
        ),
        ("build.rs", BUILD_RS.to_owned()),
        ("src/lib.rs", LIB_RS.to_owned()),
        ("src/app.rsx", APP_RSX.to_owned()),
        (
            "public/index.html",
            "<!doctype html>\n<html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"></head><body><div id=\"root\"></div><script type=\"module\">import init from \"./pkg/app.js\"; await init();</script></body></html>\n".to_owned(),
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
