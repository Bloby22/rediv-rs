//! Detection of a Tauri webview environment.

pub fn is_tauri() -> Result<bool, wasm_bindgen::JsValue> {
    let global = js_sys::global();
    js_sys::Reflect::get(&global, &"__TAURI_INTERNALS__".into())
        .map(|value| !value.is_null() && !value.is_undefined())
}
