//! Applying virtual tree changes to the browser DOM.

use wasm_bindgen::JsValue;
use web_sys::Element;

use crate::runtime::diff::Change;

pub fn apply(_root: &Element, _changes: &[Change]) -> Result<(), JsValue> {
    for change in _changes {
        match change {
            Change::Replace(node) => {
                _root.set_inner_html("");
                _root.append_child(&crate::runtime::dom::render_node(node)?)?;
            }
            Change::Remove => _root.set_inner_html(""),
        }
    }
    Ok(())
}
