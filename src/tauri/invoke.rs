//! Invocation of native Tauri commands from the webview.

use js_sys::{Function, Promise, Reflect};
use serde::de::DeserializeOwned;
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;

pub async fn invoke<T: DeserializeOwned>(command: &str, args: JsValue) -> Result<T, JsValue> {
    let value = invoke_value(command, args).await?;
    serde_wasm_bindgen::from_value(value).map_err(|error| JsValue::from_str(&error.to_string()))
}

pub(crate) async fn invoke_value(command: &str, args: JsValue) -> Result<JsValue, JsValue> {
    let global = js_sys::global();
    let internals = Reflect::get(&global, &"__TAURI_INTERNALS__".into())?;
    if internals.is_null() || internals.is_undefined() {
        return Err(JsValue::from_str("Tauri internals are unavailable"));
    }
    let invoke: Function = Reflect::get(&internals, &"invoke".into())?.dyn_into()?;
    let promise: Promise = invoke
        .call2(&internals, &command.into(), &args)?
        .dyn_into()?;
    JsFuture::from(promise).await
}
