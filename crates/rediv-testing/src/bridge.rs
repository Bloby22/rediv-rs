//! Conversion from Rediv runtime nodes (wasm32 only).
//!
//! The runtime `Node` holds `web_sys` handles and its handlers expect
//! a real browser `Event`, so a converted tree cannot *run* those
//! handlers natively — they become recording stubs named after their
//! event (`on:click="click"` in snapshots, assertable via
//! `Screen::assert_fired_handler`). Structure, attributes, classes,
//! styles, keys and text convert faithfully, which is enough to
//! query and snapshot a real component's output in a wasm test, and
//! to assert which handlers it wired up.

use rediv::runtime::node::{Node, VElement as RuntimeElement};

use crate::harness::{Screen, render};
use crate::vnode::{Handler, VElement, VNode};

/// Convert a runtime `Node` into this crate's [`VNode`].
pub fn from_runtime_node(node: &Node) -> VNode {
    match node {
        Node::Empty => VNode::Empty,
        Node::Text(text) => VNode::Text(text.clone()),
        Node::Element(element) => VNode::Element(from_runtime_element(element)),
        Node::Fragment(children) => {
            VNode::Fragment(children.iter().map(from_runtime_node).collect())
        }
        Node::Keyed { key, node } => {
            let mut converted = from_runtime_node(node);
            if let VNode::Element(element) = &mut converted {
                element.key = Some(key.clone());
            }
            converted
        }
        Node::Style(css) => crate::vnode::el("style").child(css.clone()).build(),
        Node::Script(code) => crate::vnode::el("script").child(code.clone()).build(),
    }
}

fn from_runtime_element(element: &RuntimeElement) -> VElement {
    let mut converted = VElement {
        tag: element.tag.clone(),
        attrs: element.attrs.clone(),
        classes: element.classes.clone(),
        styles: element.styles.clone(),
        key: element.key.clone(),
        events: element
            .events
            .iter()
            .map(|handler| Handler::stub(handler.name.clone(), handler.name.clone()))
            .collect(),
        children: element.children.iter().map(from_runtime_node).collect(),
    };
    if let Some(html) = &element.inner_html {
        converted.set_attr("inner-html", html.clone());
    }
    converted
}

impl From<&Node> for VNode {
    fn from(node: &Node) -> Self {
        from_runtime_node(node)
    }
}

impl From<Node> for VNode {
    fn from(node: Node) -> Self {
        from_runtime_node(&node)
    }
}

/// Mount a real Rediv component closure, converting each render into
/// a [`VNode`] tree for querying/snapshotting. Handlers are recording
/// stubs (see the module docs), so clicking asserts wiring, not
/// behaviour — behaviour tests belong on the native builder, where
/// closures actually run.
pub fn render_rediv<F>(mut component: F) -> Screen<impl FnMut() -> VNode>
where
    F: FnMut() -> Node + 'static,
{
    render(move || from_runtime_node(&component()))
}
