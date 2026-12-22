//! Virtual tree comparison types and entry points.

use crate::runtime::node::Node;

#[derive(Clone)]
pub enum Change {
    Replace(Node),
    Remove,
}

pub fn diff(_old: &Node, _new: &Node) -> Vec<Change> {
    if equivalent(_old, _new) {
        Vec::new()
    } else {
        vec![Change::Replace(_new.clone())]
    }
}

fn equivalent(left: &Node, right: &Node) -> bool {
    match (left, right) {
        (Node::Empty, Node::Empty) => true,
        (Node::Text(left), Node::Text(right)) => left == right,
        (Node::Style(left), Node::Style(right)) => left == right,
        (Node::Script(left), Node::Script(right)) => left == right,
        (
            Node::Keyed {
                key: left_key,
                node: left_node,
            },
            Node::Keyed {
                key: right_key,
                node: right_node,
            },
        ) => left_key == right_key && equivalent(left_node, right_node),
        (Node::Fragment(left), Node::Fragment(right)) => {
            left.len() == right.len() && left.iter().zip(right).all(|(a, b)| equivalent(a, b))
        }
        (Node::Element(left), Node::Element(right)) => {
            left.tag == right.tag
                && left.attrs == right.attrs
                && left.classes == right.classes
                && left.styles == right.styles
                && left.key == right.key
                && match (&left.node_ref, &right.node_ref) {
                    (None, None) => true,
                    (Some(left), Some(right)) => std::rc::Rc::ptr_eq(left, right),
                    _ => false,
                }
                && left.inner_html == right.inner_html
                && left.events.len() == right.events.len()
                && left.events.iter().zip(&right.events).all(|(a, b)| {
                    a.name == b.name
                        && a.options == b.options
                        && std::rc::Rc::ptr_eq(&a.callback, &b.callback)
                })
                && left.children.len() == right.children.len()
                && left
                    .children
                    .iter()
                    .zip(&right.children)
                    .all(|(a, b)| equivalent(a, b))
        }
        _ => false,
    }
}
