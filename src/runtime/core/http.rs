//! Browser fetch request and response types.

use js_sys::{Function, Object, Promise, Reflect};
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;

pub struct Response {
    pub status: u16,
    pub body: JsValue,
}

pub async fn get(url: &str) -> Result<Response, JsValue> {
    request(url, "GET", None).await
}

pub async fn post(url: &str, body: JsValue) -> Result<Response, JsValue> {
    request(url, "POST", Some(body)).await
}

async fn request(url: &str, method: &str, body: Option<JsValue>) -> Result<Response, JsValue> {
    let window =
        web_sys::window().ok_or_else(|| JsValue::from_str("browser window is unavailable"))?;
    let fetch: Function = Reflect::get(&window, &"fetch".into())?.dyn_into()?;
    let options = Object::new();
    Reflect::set(&options, &"method".into(), &method.into())?;
    if let Some(body) = body {
        Reflect::set(&options, &"body".into(), &body)?;
    }
    let promise: Promise = fetch.call2(&window, &url.into(), &options)?.dyn_into()?;
    let response = JsFuture::from(promise).await?;
    let status = Reflect::get(&response, &"status".into())?
        .as_f64()
        .ok_or_else(|| JsValue::from_str("fetch response has no numeric status"))?
        as u16;
    let text: Function = Reflect::get(&response, &"text".into())?.dyn_into()?;
    let body: Promise = text.call0(&response)?.dyn_into()?;
    let body = JsFuture::from(body).await?;
    Ok(Response { status, body })
}
