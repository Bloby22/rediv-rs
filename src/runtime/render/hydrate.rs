//! Server-rendered DOM hydration entry point.

use wasm_bindgen::JsValue;
use web_sys::Element;

use crate::runtime::node::IntoNode;

pub fn hydrate(_root: &Element, _app: impl IntoNode) -> Result<(), JsValue> {
    let rendered = crate::runtime::dom::render_node(&_app.into_node())?;
    _root.append_child(&rendered)?;
    Ok(())
}
