//! File access through Tauri plugins.

use wasm_bindgen::JsValue;

pub async fn read_text_file(path: &str) -> Result<String, JsValue> {
    let args = js_sys::Object::new();
    js_sys::Reflect::set(&args, &"path".into(), &path.into())?;
    super::invoke::invoke("plugin:fs|read_text_file", args.into()).await
}

pub async fn write_text_file(path: &str, contents: &str) -> Result<(), JsValue> {
    let args = js_sys::Object::new();
    js_sys::Reflect::set(&args, &"path".into(), &path.into())?;
    js_sys::Reflect::set(&args, &"contents".into(), &contents.into())?;
    super::invoke::invoke("plugin:fs|write_text_file", args.into()).await
}
