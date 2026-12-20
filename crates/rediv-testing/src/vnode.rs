//! The crate's own virtual tree type.
//!
//! Rediv's runtime `Node` only exists on wasm32 (it holds `web_sys`
//! handles), so tests that run natively need a mirror type. [`VNode`]
//! deliberately matches the runtime shape — element / text / fragment /
//! empty, `attrs` / `classes` / `styles` / `key` / `events` / `children`,
//! and an `el(tag).attr(..).class(..).child(..).on(..)` builder — so a
//! component written against this builder reads like the real thing, and
//! on wasm32 a runtime `Node` converts into a `VNode` (see the bridge
//! functions re-exported at the crate root).

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

/// A synthetic event delivered to handlers by the harness.
///
/// This is not a browser `Event`: it carries only what tests usually
/// assert on — the kind, the input `value` / checkbox `checked` state
/// after the interaction, and the `key` for keyboard events.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Event {
    /// Event name, e.g. `"click"`, `"input"`, `"keydown"`, `"submit"`.
    pub kind: String,
    /// Current value of the target for `input` / `change` events.
    pub value: Option<String>,
    /// Checked state of the target for checkbox/radio `change` events.
    pub checked: Option<bool>,
    /// Key name for keyboard events, e.g. `"Enter"`, `"a"`, `"Escape"`.
    pub key: Option<String>,
}

impl Event {
    /// A plain event of the given kind.
    pub fn new(kind: impl Into<String>) -> Self {
        Self {
            kind: kind.into(),
            ..Self::default()
        }
    }

    /// An `input`/`change` event carrying the target's new value.
    pub fn with_value(kind: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            kind: kind.into(),
            value: Some(value.into()),
            ..Self::default()
        }
    }

    /// A keyboard event carrying a key name.
    pub fn with_key(kind: impl Into<String>, key: impl Into<String>) -> Self {
        Self {
            kind: kind.into(),
            key: Some(key.into()),
            ..Self::default()
        }
    }

    /// A `change` event carrying a checkbox/radio checked state.
    pub fn with_checked(kind: impl Into<String>, checked: bool) -> Self {
        Self {
            kind: kind.into(),
            checked: Some(checked),
            ..Self::default()
        }
    }
}

/// The closure stored for an event handler.
pub type HandlerCallback = Rc<RefCell<dyn FnMut(&Event)>>;

/// One event handler attached to an element.
///
/// Handlers may carry a human-readable `id` (set with
/// [`El::on_named`] / [`El::handler_id`]) so tests can assert *which*
/// handler fired via the harness's fired-event log, even when the
/// closure itself is opaque. A handler with no callback is a recording
/// stub: firing it is logged but nothing else happens. Stubs are what
/// the wasm bridge produces from runtime nodes, whose callbacks expect
/// a real browser event.
#[derive(Clone)]
pub struct Handler {
    /// Event name this handler listens for, e.g. `"click"`.
    pub event: String,
    /// Optional test-facing name, e.g. `"save"`.
    pub id: Option<String>,
    /// The closure to run, or `None` for a recording stub.
    pub callback: Option<HandlerCallback>,
}

impl Handler {
    /// A handler with a closure and no id.
    pub fn new<F>(event: impl Into<String>, callback: F) -> Self
    where
        F: FnMut(&Event) + 'static,
    {
        Self {
            event: event.into(),
            id: None,
            callback: Some(Rc::new(RefCell::new(callback))),
        }
    }

    /// A handler with a closure and a test-facing id.
    pub fn named<F>(event: impl Into<String>, id: impl Into<String>, callback: F) -> Self
    where
        F: FnMut(&Event) + 'static,
    {
        Self {
            event: event.into(),
            id: Some(id.into()),
            callback: Some(Rc::new(RefCell::new(callback))),
        }
    }

    /// A recording stub: firing is logged, nothing runs.
    pub fn stub(event: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            event: event.into(),
            id: Some(id.into()),
            callback: None,
        }
    }

    /// Run the callback, if any. Returns whether a callback ran.
    pub fn fire(&self, event: &Event) -> bool {
        match &self.callback {
            Some(callback) => {
                callback.borrow_mut()(event);
                true
            }
            None => false,
        }
    }
}

impl fmt::Debug for Handler {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Handler")
            .field("event", &self.event)
            .field("id", &self.id)
            .field("has_callback", &self.callback.is_some())
            .finish()
    }
}

/// A virtual element: tag, attributes, classes, styles, handlers, children.
#[derive(Clone, Debug, Default)]
pub struct VElement {
    /// Tag name, lower-case as written by the builder (e.g. `"button"`).
    pub tag: String,
    /// Attributes in insertion order. Use [`VElement::attr`] to read one.
    pub attrs: Vec<(String, String)>,
    /// Class names, one entry per class.
    pub classes: Vec<String>,
    /// Inline styles as `(property, value)` pairs.
    pub styles: Vec<(String, String)>,
    /// Optional reconciliation key, mirroring the runtime.
    pub key: Option<String>,
    /// Event handlers attached to this element.
    pub events: Vec<Handler>,
    /// Child nodes.
    pub children: Vec<VNode>,
}

impl VElement {
    /// Value of attribute `name`, if present. Attribute names are
    /// matched case-insensitively, like HTML.
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    /// Whether attribute `name` is present (even with an empty value,
    /// which is how boolean attributes like `disabled` are stored).
    pub fn has_attr(&self, name: &str) -> bool {
        self.attr(name).is_some()
    }

    /// Set an attribute, replacing any existing one of the same name.
    pub fn set_attr(&mut self, name: &str, value: impl Into<String>) {
        if let Some(slot) = self
            .attrs
            .iter_mut()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
        {
            slot.1 = value.into();
        } else {
            self.attrs.push((name.to_string(), value.into()));
        }
    }

    /// Remove an attribute. Returns whether one was present.
    pub fn remove_attr(&mut self, name: &str) -> bool {
        let before = self.attrs.len();
        self.attrs
            .retain(|(key, _)| !key.eq_ignore_ascii_case(name));
        self.attrs.len() != before
    }

    /// The `id` attribute, if any.
    pub fn id(&self) -> Option<&str> {
        self.attr("id")
    }

    /// The `data-testid` attribute, if any.
    pub fn test_id(&self) -> Option<&str> {
        self.attr("data-testid")
    }

    /// Whether this element carries class `class`. Also honours a raw
    /// `class="a b"` attribute, since runtime nodes may carry either.
    pub fn has_class(&self, class: &str) -> bool {
        self.classes.iter().any(|name| name == class)
            || self
                .attr("class")
                .is_some_and(|raw| raw.split_whitespace().any(|name| name == class))
    }

    /// All class names: builder classes plus any raw `class` attribute,
    /// de-duplicated, in first-seen order.
    pub fn all_classes(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let mut push = |name: &str| {
            if !name.is_empty() && !out.iter().any(|seen| seen == name) {
                out.push(name.to_string());
            }
        };
        for class in &self.classes {
            for name in class.split_whitespace() {
                push(name);
            }
        }
        if let Some(raw) = self.attr("class") {
            for name in raw.split_whitespace() {
                push(name);
            }
        }
        out
    }

    /// Value of inline style property `name`, from the builder styles
    /// or a raw `style="..."` attribute.
    pub fn style(&self, name: &str) -> Option<String> {
        if let Some((_, value)) = self
            .styles
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
        {
            return Some(value.clone());
        }
        let raw = self.attr("style")?;
        raw.split(';').find_map(|declaration| {
            let (key, value) = declaration.split_once(':')?;
            key.trim()
                .eq_ignore_ascii_case(name)
                .then(|| value.trim().to_string())
        })
    }

    /// The element's current form value: the `value` attribute, or for
    /// a `<textarea>` its text content.
    pub fn value(&self) -> Option<String> {
        if let Some(value) = self.attr("value") {
            return Some(value.to_string());
        }
        (self.tag == "textarea").then(|| self.text_content())
    }

    /// Whether the element is disabled: `disabled` attribute, or
    /// `aria-disabled="true"` (the ARIA way, which does not stop a real
    /// browser click but is what accessible components expose).
    pub fn is_disabled(&self) -> bool {
        self.has_attr("disabled")
            || self
                .attr("aria-disabled")
                .is_some_and(|value| value.eq_ignore_ascii_case("true"))
    }

    /// Whether this element itself is hidden, ignoring ancestors:
    /// `hidden` attribute, `aria-hidden="true"`, `display: none`,
    /// `visibility: hidden`, or `<input type="hidden">`. Queries track
    /// ancestor hiding separately; see `Element::is_visible`.
    pub fn is_hidden_self(&self) -> bool {
        self.has_attr("hidden")
            || self
                .attr("aria-hidden")
                .is_some_and(|value| value.eq_ignore_ascii_case("true"))
            || self
                .style("display")
                .is_some_and(|value| value.eq_ignore_ascii_case("none"))
            || self
                .style("visibility")
                .is_some_and(|value| value.eq_ignore_ascii_case("hidden"))
            || (self.tag == "input"
                && self
                    .attr("type")
                    .is_some_and(|kind| kind.eq_ignore_ascii_case("hidden")))
    }

    /// All text under this element, whitespace-normalized, with a space
    /// between separate text nodes. `<script>`/`<style>` text is skipped.
    pub fn text_content(&self) -> String {
        let mut parts = Vec::new();
        collect_text(&VNode::Element(self.clone()), &mut parts);
        normalize_space(&parts.join(" "))
    }

    /// Text of this element's direct text children only, normalized.
    pub fn own_text(&self) -> String {
        let parts: Vec<&str> = self
            .children
            .iter()
            .filter_map(|child| match child {
                VNode::Text(text) => Some(text.as_str()),
                _ => None,
            })
            .collect();
        normalize_space(&parts.join(" "))
    }

    /// Handlers registered for `event`.
    pub fn handlers_for<'a>(&'a self, event: &'a str) -> impl Iterator<Item = &'a Handler> {
        self.events
            .iter()
            .filter(move |handler| handler.event == event)
    }
}

/// One node of the virtual tree, mirroring the runtime `Node`.
#[derive(Clone, Debug, Default)]
pub enum VNode {
    /// Renders nothing.
    #[default]
    Empty,
    /// A text node.
    Text(String),
    /// An element.
    Element(VElement),
    /// A group of children with no wrapper element.
    Fragment(Vec<VNode>),
}

impl VNode {
    /// An empty node.
    pub fn empty() -> Self {
        Self::Empty
    }

    /// The element, if this node is one.
    pub fn as_element(&self) -> Option<&VElement> {
        match self {
            Self::Element(element) => Some(element),
            _ => None,
        }
    }

    /// Mutable element access, if this node is one.
    pub fn as_element_mut(&mut self) -> Option<&mut VElement> {
        match self {
            Self::Element(element) => Some(element),
            _ => None,
        }
    }

    /// All text under this node, whitespace-normalized.
    pub fn text_content(&self) -> String {
        let mut parts = Vec::new();
        collect_text(self, &mut parts);
        normalize_space(&parts.join(" "))
    }

    /// Total number of element nodes in the tree (including self).
    pub fn element_count(&self) -> usize {
        match self {
            Self::Element(element) => {
                1 + element
                    .children
                    .iter()
                    .map(VNode::element_count)
                    .sum::<usize>()
            }
            Self::Fragment(children) => children.iter().map(VNode::element_count).sum(),
            Self::Empty | Self::Text(_) => 0,
        }
    }
}

fn collect_text(node: &VNode, parts: &mut Vec<String>) {
    match node {
        VNode::Text(text) => {
            let trimmed = normalize_space(text);
            if !trimmed.is_empty() {
                parts.push(trimmed);
            }
        }
        VNode::Element(element) => {
            if element.tag == "script" || element.tag == "style" {
                return;
            }
            for child in &element.children {
                collect_text(child, parts);
            }
        }
        VNode::Fragment(children) => {
            for child in children {
                collect_text(child, parts);
            }
        }
        VNode::Empty => {}
    }
}

/// Collapse every run of whitespace to one space and trim the ends.
/// This is the normalization all text matching in this crate uses.
pub fn normalize_space(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Conversion into a [`VNode`], mirroring the runtime's `IntoNode`.
pub trait IntoVNode {
    /// Convert into a virtual node.
    fn into_vnode(self) -> VNode;
}

impl IntoVNode for VNode {
    fn into_vnode(self) -> Self {
        self
    }
}

impl IntoVNode for El {
    fn into_vnode(self) -> VNode {
        self.build()
    }
}

impl IntoVNode for VElement {
    fn into_vnode(self) -> VNode {
        VNode::Element(self)
    }
}

impl IntoVNode for String {
    fn into_vnode(self) -> VNode {
        VNode::Text(self)
    }
}

impl IntoVNode for &str {
    fn into_vnode(self) -> VNode {
        VNode::Text(self.to_string())
    }
}

impl IntoVNode for () {
    fn into_vnode(self) -> VNode {
        VNode::Empty
    }
}

impl IntoVNode for bool {
    fn into_vnode(self) -> VNode {
        VNode::Empty
    }
}

impl<T: IntoVNode> IntoVNode for Option<T> {
    fn into_vnode(self) -> VNode {
        self.map(IntoVNode::into_vnode).unwrap_or_default()
    }
}

impl<T: IntoVNode> IntoVNode for Vec<T> {
    fn into_vnode(self) -> VNode {
        VNode::Fragment(self.into_iter().map(IntoVNode::into_vnode).collect())
    }
}

macro_rules! impl_numeric_vnode {
    ($($type:ty),+ $(,)?) => {
        $(
            impl IntoVNode for $type {
                fn into_vnode(self) -> VNode {
                    VNode::Text(self.to_string())
                }
            }
        )+
    };
}

impl_numeric_vnode!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, f32, f64);

/// A text node.
pub fn text(value: impl ToString) -> VNode {
    VNode::Text(value.to_string())
}

/// A fragment from an iterator of nodes.
pub fn fragment(children: impl IntoIterator<Item = impl IntoVNode>) -> VNode {
    VNode::Fragment(children.into_iter().map(IntoVNode::into_vnode).collect())
}

/// Element builder, mirroring the runtime `el(..)` builder.
#[derive(Default)]
pub struct El {
    element: VElement,
}

/// Start building an element: `el("button").class("primary").child("Save")`.
pub fn el(tag: impl Into<String>) -> El {
    El {
        element: VElement {
            tag: tag.into().to_ascii_lowercase(),
            ..VElement::default()
        },
    }
}

impl El {
    /// Set an attribute (replacing an earlier one of the same name).
    pub fn attr(mut self, name: impl Into<String>, value: impl ToString) -> Self {
        self.element.set_attr(&name.into(), value.to_string());
        self
    }

    /// Set a boolean attribute (`disabled`, `checked`, …) when enabled.
    pub fn bool_attr(self, name: impl Into<String>, enabled: bool) -> Self {
        if enabled { self.attr(name, "") } else { self }
    }

    /// Add a class. Accepts several space-separated names at once.
    pub fn class(mut self, class: impl Into<String>) -> Self {
        for name in class.into().split_whitespace() {
            if !self.element.classes.iter().any(|seen| seen == name) {
                self.element.classes.push(name.to_string());
            }
        }
        self
    }

    /// Add a class only when `enabled`.
    pub fn class_if(self, class: impl Into<String>, enabled: bool) -> Self {
        if enabled { self.class(class) } else { self }
    }

    /// Set an inline style property.
    pub fn style(mut self, name: impl Into<String>, value: impl ToString) -> Self {
        let name = name.into();
        if let Some(slot) = self
            .element
            .styles
            .iter_mut()
            .find(|(key, _)| key.eq_ignore_ascii_case(&name))
        {
            slot.1 = value.to_string();
        } else {
            self.element.styles.push((name, value.to_string()));
        }
        self
    }

    /// Set the reconciliation key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.element.key = Some(key.into());
        self
    }

    /// Set the `id` attribute.
    pub fn id(self, id: impl Into<String>) -> Self {
        self.attr("id", id.into())
    }

    /// Set `data-testid`, for [`crate::Screen::get_by_test_id`].
    pub fn test_id(self, test_id: impl Into<String>) -> Self {
        self.attr("data-testid", test_id.into())
    }

    /// Set an explicit ARIA `role`.
    pub fn role(self, role: impl Into<String>) -> Self {
        self.attr("role", role.into())
    }

    /// Set `aria-label` (the accessible name).
    pub fn aria_label(self, label: impl Into<String>) -> Self {
        self.attr("aria-label", label.into())
    }

    /// Set the `placeholder` attribute.
    pub fn placeholder(self, placeholder: impl Into<String>) -> Self {
        self.attr("placeholder", placeholder.into())
    }

    /// Set the `value` attribute (form controls).
    pub fn value(self, value: impl ToString) -> Self {
        self.attr("value", value)
    }

    /// Set or clear the `disabled` attribute.
    pub fn disabled(self, disabled: bool) -> Self {
        self.bool_attr("disabled", disabled)
    }

    /// Attach an event handler closure. It receives the synthetic
    /// [`Event`] the harness fires.
    pub fn on<F>(mut self, event: impl Into<String>, handler: F) -> Self
    where
        F: FnMut(&Event) + 'static,
    {
        self.element.events.push(Handler::new(event, handler));
        self
    }

    /// Attach a handler with a test-facing id, so the fired-event log
    /// can tell handlers apart: `.on_named("click", "save", ..)`.
    pub fn on_named<F>(
        mut self,
        event: impl Into<String>,
        id: impl Into<String>,
        handler: F,
    ) -> Self
    where
        F: FnMut(&Event) + 'static,
    {
        self.element.events.push(Handler::named(event, id, handler));
        self
    }

    /// Attach a recording stub handler under `id`, with no closure.
    /// Useful when the component under test is described by its tree
    /// shape and the test only asserts the handler *would* fire.
    pub fn handler_id(mut self, event: impl Into<String>, id: impl Into<String>) -> Self {
        self.element.events.push(Handler::stub(event, id));
        self
    }

    /// Shorthand for `.on("click", handler)`.
    pub fn on_click<F>(self, handler: F) -> Self
    where
        F: FnMut(&Event) + 'static,
    {
        self.on("click", handler)
    }

    /// Append one child (text, element builder, `Option`, `Vec`, …).
    pub fn child(mut self, child: impl IntoVNode) -> Self {
        self.element.children.push(child.into_vnode());
        self
    }

    /// Append several children.
    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoVNode>) -> Self {
        self.element
            .children
            .extend(children.into_iter().map(IntoVNode::into_vnode));
        self
    }

    /// Append a text child. Shorthand for `.child(text)`.
    pub fn text(self, text: impl ToString) -> Self {
        self.child(text.to_string())
    }

    /// Finish building.
    pub fn build(self) -> VNode {
        VNode::Element(self.element)
    }
}
