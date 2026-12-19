//! Tauri webview window controls.

use wasm_bindgen::JsValue;

async fn window_command(command: &str) -> Result<(), JsValue> {
    let args = js_sys::Object::new();
    super::invoke::invoke_value(command, args.into()).await?;
    Ok(())
}

pub async fn minimize() -> Result<(), JsValue> {
    window_command("plugin:window|minimize").await
}

pub async fn maximize() -> Result<(), JsValue> {
    window_command("plugin:window|maximize").await
}

pub async fn close() -> Result<(), JsValue> {
    window_command("plugin:window|close").await
}
