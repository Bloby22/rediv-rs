//! Link properties for client-side navigation.

use crate::runtime::node::{IntoNode, Node, el};

pub struct Link {
    pub to: String,
    pub children: Node,
}

impl Link {
    pub fn new(_to: impl Into<String>, _children: Node) -> Self {
        Self {
            to: _to.into(),
            children: _children,
        }
    }
}

impl IntoNode for Link {
    fn into_node(self) -> Node {
        let destination = self.to.clone();
        el("a")
            .attr("href", &self.to)
            .on("click", move |event| {
                event.prevent_default();
                if let Err(error) = super::history::navigate(&destination) {
                    web_sys::console::error_1(&error);
                }
            })
            .child(self.children)
            .build()
    }
}
