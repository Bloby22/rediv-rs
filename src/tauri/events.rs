//! Tauri event listener and emitter entry points.

use js_sys::{Function, Object, Reflect};
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen::closure::Closure;

pub type ListenerId = u32;

pub async fn emit(event: &str, payload: JsValue) -> Result<(), JsValue> {
    let args = Object::new();
    Reflect::set(&args, &"event".into(), &event.into())?;
    Reflect::set(&args, &"payload".into(), &payload)?;
    super::invoke::invoke_value("plugin:event|emit", args.into()).await?;
    Ok(())
}

pub async fn listen(
    event: &str,
    callback: impl FnMut(JsValue) + 'static,
) -> Result<ListenerId, JsValue> {
    let global = js_sys::global();
    let internals = Reflect::get(&global, &"__TAURI_INTERNALS__".into())?;
    let transform: Function = Reflect::get(&internals, &"transformCallback".into())?.dyn_into()?;
    let closure = Closure::<dyn FnMut(JsValue)>::new(callback);
    let id = transform
        .call2(&internals, closure.as_ref(), &false.into())?
        .as_f64()
        .ok_or_else(|| JsValue::from_str("Tauri did not return a listener identifier"))?
        as u32;
    closure.forget();
    let args = Object::new();
    Reflect::set(&args, &"event".into(), &event.into())?;
    Reflect::set(&args, &"handler".into(), &id.into())?;
    super::invoke::invoke_value("plugin:event|listen", args.into()).await?;
    Ok(id)
}

pub async fn unlisten(id: ListenerId) -> Result<(), JsValue> {
    let args = Object::new();
    Reflect::set(&args, &"eventId".into(), &id.into())?;
    super::invoke::invoke_value("plugin:event|unlisten", args.into()).await?;
    Ok(())
}
