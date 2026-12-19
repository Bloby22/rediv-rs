//! Browser timer entry points.

use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen::closure::Closure;

pub type TimerId = i32;

pub fn set_timeout(
    callback: impl FnOnce() + 'static,
    milliseconds: i32,
) -> Result<TimerId, JsValue> {
    let window =
        web_sys::window().ok_or_else(|| JsValue::from_str("browser window is unavailable"))?;
    let callback = Closure::once_into_js(callback);
    window.set_timeout_with_callback_and_timeout_and_arguments_0(
        callback.unchecked_ref(),
        milliseconds,
    )
}

pub fn clear_timeout(id: TimerId) -> Result<(), JsValue> {
    let window =
        web_sys::window().ok_or_else(|| JsValue::from_str("browser window is unavailable"))?;
    window.clear_timeout_with_handle(id);
    Ok(())
}
