//! Native dialog entry points exposed to the webview.

use wasm_bindgen::JsValue;

pub async fn open_file() -> Result<Option<String>, JsValue> {
    super::invoke::invoke("plugin:dialog|open", js_sys::Object::new().into()).await
}

pub async fn save_file() -> Result<Option<String>, JsValue> {
    super::invoke::invoke("plugin:dialog|save", js_sys::Object::new().into()).await
}
