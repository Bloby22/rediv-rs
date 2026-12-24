//! Virtual nodes, element builders, and conversions from Rust values.

use std::cell::RefCell;
use std::rc::Rc;

use web_sys::Event;

#[derive(Clone)]
pub enum Node {
    Empty,
    Text(String),
    Element(VElement),
    Fragment(Vec<Node>),
    Keyed {
        key: String,
        node: Box<Node>,
    },
    Style(String),
    /// Inline `<script>`; the code is raw JavaScript text.
    Script(String),
}

impl Node {
    pub fn empty() -> Self {
        Self::Empty
    }
}

#[derive(Clone)]
pub struct VElement {
    pub tag: String,
    pub attrs: Vec<(String, String)>,
    pub classes: Vec<String>,
    pub styles: Vec<(String, String)>,
    pub key: Option<String>,
    pub node_ref: Option<NodeRef>,
    pub inner_html: Option<String>,
    pub events: Vec<EventHandler>,
    pub children: Vec<Node>,
}

pub type Element = Node;
pub type Children = Vec<Node>;
pub type NodeRef = Rc<RefCell<Option<web_sys::Element>>>;
pub type EventCallback = Rc<RefCell<Box<dyn FnMut(Event)>>>;

#[derive(Clone)]
pub struct EventHandler {
    pub name: String,
    pub options: EventOpts,
    pub callback: EventCallback,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EventOpts {
    pub capture: bool,
    pub once: bool,
    pub passive: bool,
}

pub trait IntoNode {
    fn into_node(self) -> Node;
}

impl IntoNode for Node {
    fn into_node(self) -> Node {
        self
    }
}

impl IntoNode for String {
    fn into_node(self) -> Node {
        text(self)
    }
}

impl IntoNode for &str {
    fn into_node(self) -> Node {
        text(self)
    }
}

impl IntoNode for () {
    fn into_node(self) -> Node {
        Node::empty()
    }
}

impl<T: IntoNode> IntoNode for Option<T> {
    fn into_node(self) -> Node {
        self.map(IntoNode::into_node).unwrap_or_else(Node::empty)
    }
}

impl<T: IntoNode> IntoNode for Vec<T> {
    fn into_node(self) -> Node {
        fragment(self)
    }
}

impl IntoNode for bool {
    fn into_node(self) -> Node {
        Node::empty()
    }
}

macro_rules! impl_numeric_node {
    ($($type:ty),+ $(,)?) => {
        $(
            impl IntoNode for $type {
                fn into_node(self) -> Node {
                    text(self)
                }
            }
        )+
    };
}

impl_numeric_node!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, f32, f64);

#[derive(Default)]
pub struct El {
    tag: String,
    attrs: Vec<(String, String)>,
    classes: Vec<String>,
    styles: Vec<(String, String)>,
    key: Option<String>,
    node_ref: Option<NodeRef>,
    inner_html: Option<String>,
    events: Vec<EventHandler>,
    children: Vec<Node>,
}

pub fn el(tag: impl Into<String>) -> El {
    El {
        tag: tag.into(),
        ..El::default()
    }
}

impl El {
    pub fn attr(mut self, name: impl Into<String>, value: impl ToString) -> Self {
        self.attrs.push((name.into(), value.to_string()));
        self
    }

    pub fn bool_attr(self, name: impl Into<String>, enabled: bool) -> Self {
        if enabled { self.attr(name, "") } else { self }
    }

    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.classes.push(class.into());
        self
    }

    pub fn class_if(self, class: impl Into<String>, enabled: bool) -> Self {
        if enabled { self.class(class) } else { self }
    }

    pub fn style(mut self, name: impl Into<String>, value: impl ToString) -> Self {
        self.styles.push((name.into(), value.to_string()));
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn node_ref(mut self, node_ref: NodeRef) -> Self {
        self.node_ref = Some(node_ref);
        self
    }

    pub fn inner_html(mut self, html: impl Into<String>) -> Self {
        self.inner_html = Some(html.into());
        self
    }

    pub fn spread<I, K, V>(mut self, attributes: I) -> Self
    where
        I: IntoIterator<Item = (K, V)>,
        K: Into<String>,
        V: ToString,
    {
        self.attrs.extend(
            attributes
                .into_iter()
                .map(|(name, value)| (name.into(), value.to_string())),
        );
        self
    }

    pub fn on<F>(self, event: impl Into<String>, handler: F) -> Self
    where
        F: FnMut(Event) + 'static,
    {
        self.on_with(event, EventOpts::default(), handler)
    }

    pub fn on_with<F>(mut self, event: impl Into<String>, options: EventOpts, handler: F) -> Self
    where
        F: FnMut(Event) + 'static,
    {
        self.events.push(EventHandler {
            name: event.into(),
            options,
            callback: Rc::new(RefCell::new(Box::new(handler))),
        });
        self
    }

    pub fn bind_value<F>(self, value: impl ToString, mut setter: F) -> Self
    where
        F: FnMut(String) + 'static,
    {
        self.attr("value", value)
            .on("input", move |event| match event.target() {
                Some(target) => match js_sys::Reflect::get(&target, &"value".into()) {
                    Ok(value) => match value.as_string() {
                        Some(value) => setter(value),
                        None => web_sys::console::error_1(
                            &"input event target has no string value".into(),
                        ),
                    },
                    Err(error) => web_sys::console::error_1(&error),
                },
                None => web_sys::console::error_1(&"input event has no target".into()),
            })
    }

    pub fn bind_checked<F>(self, checked: bool, mut setter: F) -> Self
    where
        F: FnMut(bool) + 'static,
    {
        self.bool_attr("checked", checked)
            .on("change", move |event| match event.target() {
                Some(target) => match js_sys::Reflect::get(&target, &"checked".into()) {
                    Ok(value) => match value.as_bool() {
                        Some(value) => setter(value),
                        None => web_sys::console::error_1(
                            &"checkbox event target has no boolean checked value".into(),
                        ),
                    },
                    Err(error) => web_sys::console::error_1(&error),
                },
                None => web_sys::console::error_1(&"change event has no target".into()),
            })
    }

    pub fn child(mut self, child: impl IntoNode) -> Self {
        self.children.push(child.into_node());
        self
    }

    pub fn build(self) -> Node {
        Node::Element(VElement {
            tag: self.tag,
            attrs: self.attrs,
            classes: self.classes,
            styles: self.styles,
            key: self.key,
            node_ref: self.node_ref,
            inner_html: self.inner_html,
            events: self.events,
            children: self.children,
        })
    }
}

/// A builder can be used as a child directly, without calling `build()`.
impl IntoNode for El {
    fn into_node(self) -> Node {
        self.build()
    }
}

pub fn text(value: impl ToString) -> Node {
    Node::Text(value.to_string())
}

pub fn fragment(children: impl IntoIterator<Item = impl IntoNode>) -> Node {
    Node::Fragment(children.into_iter().map(IntoNode::into_node).collect())
}

pub fn keyed(key: impl Into<String>, node: impl IntoNode) -> Node {
    Node::Keyed {
        key: key.into(),
        node: Box::new(node.into_node()),
    }
}

pub fn style_node(css: impl Into<String>) -> Node {
    Node::Style(css.into())
}

/// An inline `<script>` element holding raw JavaScript, as written in
/// `.rsx` markup. For an external file use
/// `el("script").attr("src", url).build()` instead.
pub fn script_node(code: impl Into<String>) -> Node {
    Node::Script(code.into())
}

pub fn node_ref() -> NodeRef {
    Rc::new(RefCell::new(None))
}
