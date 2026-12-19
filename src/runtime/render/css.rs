//! Scoped stylesheet registration.

use wasm_bindgen::JsValue;

pub fn inject_style(_id: &str, _css: &str) -> Result<(), JsValue> {
    let document = crate::runtime::dom::document()?;
    if let Some(existing) = document.get_element_by_id(_id) {
        existing.set_inner_html(_css);
        return Ok(());
    }
    let style = document.create_element("style")?;
    style.set_id(_id);
    style.set_inner_html(_css);
    let parent = document
        .body()
        .ok_or_else(|| JsValue::from_str("document has no style insertion point"))?;
    parent.append_child(&style)?;
    Ok(())
}
