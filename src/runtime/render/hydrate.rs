//! Taking over HTML that is already on the page.

use wasm_bindgen::JsValue;
use web_sys::Element;

use crate::runtime::node::IntoNode;
use crate::runtime::patch::adopt;

/// Make the existing content of `root` the rendering of `app`: matching DOM
/// nodes are kept and get their event listeners, for the life of the page.
///
/// For a component with state use
/// [`hydrate_component`](crate::runtime::hydrate_component).
pub fn hydrate(root: &Element, app: impl IntoNode) -> Result<(), JsValue> {
    let document = crate::runtime::dom::document()?;
    let node = app.into_node();
    let children = adopt(&document, root, std::slice::from_ref(&node))?;
    let mut refs = Vec::new();
    for child in &children {
        child.node_refs(&mut refs);
    }
    for (node_ref, element) in refs {
        *node_ref.borrow_mut() = Some(element);
    }
    for child in children {
        child.forget_listeners();
    }
    Ok(())
}
