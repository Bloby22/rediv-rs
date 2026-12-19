//! Browser local and session storage entry points.

use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;

pub fn local_get(key: &str) -> Result<Option<String>, JsValue> {
    get_item("localStorage", key)
}

pub fn local_set(key: &str, value: &str) -> Result<(), JsValue> {
    set_item("localStorage", key, value)
}

pub fn session_get(key: &str) -> Result<Option<String>, JsValue> {
    get_item("sessionStorage", key)
}

pub fn session_set(key: &str, value: &str) -> Result<(), JsValue> {
    set_item("sessionStorage", key, value)
}

fn get_item(storage_name: &str, key: &str) -> Result<Option<String>, JsValue> {
    let storage = storage_object(storage_name)?;
    let get_item: js_sys::Function =
        js_sys::Reflect::get(&storage, &"getItem".into())?.dyn_into()?;
    let result = get_item.call1(&storage, &key.into())?;
    if result.is_null() || result.is_undefined() {
        Ok(None)
    } else {
        result
            .as_string()
            .map(Some)
            .ok_or_else(|| JsValue::from_str("storage returned a non-string value"))
    }
}

fn set_item(storage_name: &str, key: &str, value: &str) -> Result<(), JsValue> {
    let storage = storage_object(storage_name)?;
    let set_item: js_sys::Function =
        js_sys::Reflect::get(&storage, &"setItem".into())?.dyn_into()?;
    set_item.call2(&storage, &key.into(), &value.into())?;
    Ok(())
}

fn storage_object(name: &str) -> Result<JsValue, JsValue> {
    let window =
        web_sys::window().ok_or_else(|| JsValue::from_str("browser window is unavailable"))?;
    let storage = js_sys::Reflect::get(&window, &name.into())?;
    if storage.is_null() || storage.is_undefined() {
        Err(JsValue::from_str("browser storage is unavailable"))
    } else {
        Ok(storage)
    }
}
