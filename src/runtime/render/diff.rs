//! Virtual tree comparison: how new nodes are paired with old ones.
//!
//! The DOM work is in [`crate::runtime::patch`]. This module only answers
//! questions about virtual nodes: which of them occupy a DOM node, what
//! identifies each one between renders, and which attributes it has.

use std::collections::BTreeMap;

use crate::runtime::node::{Node, VElement};

/// One virtual node that becomes exactly one DOM node, plus the identity
/// that pairs it with its counterpart in the previous render.
pub(crate) struct Slot<'a> {
    pub id: String,
    pub node: &'a Node,
}

/// Flatten fragments and key wrappers into the DOM children they produce.
///
/// An unkeyed node is identified by its position in the markup, counting a
/// fragment as one position. A list that grows or shrinks therefore does
/// not shift the identity of the siblings that follow it.
pub(crate) fn slots(children: &[Node]) -> Vec<Slot<'_>> {
    let mut out = Vec::new();
    for (index, child) in children.iter().enumerate() {
        push_slot(child, "", index, None, &mut out);
    }
    out
}

fn push_slot<'a>(
    node: &'a Node,
    scope: &str,
    index: usize,
    key: Option<&str>,
    out: &mut Vec<Slot<'a>>,
) {
    if let Node::Keyed { key, node } = node {
        return push_slot(node, scope, index, Some(key), out);
    }
    let own_key = match node {
        Node::Element(element) => element.key.as_deref(),
        _ => None,
    };
    // The length prefix keeps a key containing `/` from imitating a path.
    let id = match key.or(own_key) {
        Some(key) => format!("{scope}k{}:{key}", key.len()),
        None => format!("{scope}i{index}"),
    };
    match node {
        Node::Fragment(children) => {
            let scope = format!("{id}/");
            for (index, child) in children.iter().enumerate() {
                push_slot(child, &scope, index, None, out);
            }
        }
        _ => out.push(Slot { id, node }),
    }
}

/// Whether the DOM node made for `old` can be updated to show `new`.
pub(crate) fn compatible(old: &Node, new: &Node) -> bool {
    match (old, new) {
        (Node::Empty, Node::Empty)
        | (Node::Text(_), Node::Text(_))
        | (Node::Style(_), Node::Style(_)) => true,
        // A script runs when inserted, so changed code needs a new element.
        (Node::Script(old), Node::Script(new)) => old == new,
        (Node::Element(old), Node::Element(new)) => old.tag == new.tag,
        _ => false,
    }
}

/// The DOM attributes of an element, with `class` and `style` merged from
/// both the attributes and the builder's class and style lists.
pub(crate) fn attributes(spec: &VElement) -> BTreeMap<&str, String> {
    let mut out = BTreeMap::new();
    let mut class = "";
    let mut style = "";
    for (name, value) in &spec.attrs {
        match name.as_str() {
            "class" => class = value,
            "style" => style = value,
            name => {
                out.insert(name, value.clone());
            }
        }
    }
    let classes: Vec<&str> = class
        .split_whitespace()
        .chain(spec.classes.iter().map(String::as_str))
        .collect();
    if !classes.is_empty() {
        out.insert("class", classes.join(" "));
    }
    let extra = spec
        .styles
        .iter()
        .map(|(name, value)| format!("{name}:{value}"));
    let styles: Vec<String> = std::iter::once(style.to_string())
        .chain(extra)
        .filter(|value| !value.is_empty())
        .collect();
    if !styles.is_empty() {
        out.insert("style", styles.join(";"));
    }
    out
}
