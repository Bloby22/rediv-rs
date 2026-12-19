//! Browser history navigation entry points.

use wasm_bindgen::JsValue;

pub fn current_path() -> Result<String, JsValue> {
    web_sys::window()
        .ok_or_else(|| JsValue::from_str("browser window is unavailable"))?
        .location()
        .pathname()
}

pub fn navigate(_path: &str) -> Result<(), JsValue> {
    let window =
        web_sys::window().ok_or_else(|| JsValue::from_str("browser window is unavailable"))?;
    window
        .history()?
        .push_state_with_url(&JsValue::NULL, "", Some(_path))
}
