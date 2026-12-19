//! Built-in project template lookup.

pub fn template_names() -> &'static [&'static str] {
    &["web", "web-router", "tauri", "minimal"]
}

pub fn template_file(_template: &str, _path: &str) -> Option<&'static [u8]> {
    None
}
