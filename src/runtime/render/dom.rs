//! Browser DOM access helpers.

use wasm_bindgen::JsValue;
use web_sys::{Document, Element as DomElement, Node as DomNode, Text};

use crate::runtime::node::Node;
use crate::runtime::patch::reconcile;

pub fn document() -> Result<Document, JsValue> {
    web_sys::window()
        .and_then(|window| window.document())
        .ok_or_else(|| JsValue::from_str("browser document is unavailable"))
}

pub fn create_element(tag: &str) -> Result<DomElement, JsValue> {
    document()?.create_element(tag)
}

pub fn create_text(value: &str) -> Result<Text, JsValue> {
    Ok(document()?.create_text_node(value))
}

/// Render a node once, outside [`mount_component`](crate::runtime::mount).
/// Its event listeners live as long as the page.
pub fn render_node(node: &Node) -> Result<DomNode, JsValue> {
    let document = document()?;
    let fragment = document.create_document_fragment();
    let mut children = Vec::new();
    reconcile(
        &document,
        &fragment,
        &mut children,
        std::slice::from_ref(node),
    )?;
    let mut refs = Vec::new();
    for child in &children {
        child.node_refs(&mut refs);
    }
    for (node_ref, element) in refs {
        *node_ref.borrow_mut() = Some(element);
    }
    // A single node is returned as itself, a list as a document fragment.
    let single = match children.as_slice() {
        [only] => Some(only.dom().clone()),
        _ => None,
    };
    for child in children {
        child.forget_listeners();
    }
    Ok(single.unwrap_or_else(|| fragment.into()))
}
