//! Built-in project template lookup.

pub fn template_names() -> &'static [&'static str] {
    &["web", "web-router", "tauri", "minimal"]
}

pub fn template_file(_template: &str, _path: &str) -> Option<&'static [u8]> {
    match (_template, _path) {
        ("web", "rediv.toml") => Some(include_bytes!("../../templates/web/rediv.toml")),
        ("web", "Cargo.toml.tpl") => Some(include_bytes!("../../templates/web/Cargo.toml.tpl")),
        ("web", "src/main.rsx") => Some(include_bytes!("../../templates/web/src/main.rsx")),
        ("tauri", "rediv.toml") => Some(include_bytes!("../../templates/tauri/rediv.toml")),
        ("minimal", _) => None,
        _ => None,
    }
}
