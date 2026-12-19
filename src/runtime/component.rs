//! Component and properties interfaces.

use crate::runtime::node::{Children, Node};

pub trait Props: 'static {}

pub trait Component {
    type Properties: Props;

    fn render(&self, children: Children) -> Node;
}
