//! Keeping the browser DOM in step with the virtual tree.
//!
//! [`Live`] pairs each DOM node with the virtual node it shows. Updating it
//! changes only what differs, so focus, caret position, scroll offsets and
//! uncontrolled form values survive a re-render.

use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{AddEventListenerOptions, Document, Element, Event, Node as DomNode};

use crate::runtime::diff::{Slot, attributes, compatible, slots};
use crate::runtime::node::{EventHandler, Node, NodeRef, VElement};

/// A rendered node: the DOM node and everything needed to update it.
pub(crate) struct Live {
    id: String,
    node: Node,
    dom: DomNode,
    listeners: Vec<Listener>,
    children: Vec<Live>,
}

/// An element that is no longer tracked can still be referenced by the
/// page, so its listeners are removed before their closures are freed.
impl Drop for Live {
    fn drop(&mut self) {
        for listener in self.listeners.drain(..) {
            if let Err(error) = listener.detach(&self.dom) {
                web_sys::console::error_1(&error);
            }
        }
    }
}

struct Listener {
    handler: EventHandler,
    closure: Closure<dyn FnMut(Event)>,
}

impl Listener {
    fn attach(target: &Element, handler: &EventHandler) -> Result<Self, JsValue> {
        let callback = handler.callback.clone();
        let closure = Closure::<dyn FnMut(Event)>::new(move |event| {
            (*callback.borrow_mut())(event);
        });
        let options = AddEventListenerOptions::new();
        options.set_capture(handler.options.capture);
        options.set_once(handler.options.once);
        options.set_passive(handler.options.passive);
        target.add_event_listener_with_callback_and_add_event_listener_options(
            &handler.name,
            closure.as_ref().unchecked_ref(),
            &options,
        )?;
        Ok(Self {
            handler: handler.clone(),
            closure,
        })
    }

    fn detach(self, target: &DomNode) -> Result<(), JsValue> {
        target.remove_event_listener_with_callback_and_bool(
            &self.handler.name,
            self.closure.as_ref().unchecked_ref(),
            self.handler.options.capture,
        )
    }

    fn same(&self, handler: &EventHandler) -> bool {
        self.handler.name == handler.name
            && self.handler.options == handler.options
            && Rc::ptr_eq(&self.handler.callback, &handler.callback)
    }
}

impl Live {
    /// The DOM node this entry owns.
    pub(crate) fn dom(&self) -> &DomNode {
        &self.dom
    }

    /// Hand the listeners to the browser for the lifetime of the page.
    pub(crate) fn forget_listeners(mut self) {
        for listener in self.listeners.drain(..) {
            listener.closure.forget();
        }
        for child in std::mem::take(&mut self.children) {
            child.forget_listeners();
        }
    }

    /// Collect every node ref in this subtree with the element it names.
    pub(crate) fn node_refs(&self, out: &mut Vec<(NodeRef, Element)>) {
        if let Node::Element(spec) = &self.node {
            if let (Some(node_ref), Some(element)) = (&spec.node_ref, self.dom.dyn_ref()) {
                out.push((node_ref.clone(), Element::clone(element)));
            }
        }
        for child in &self.children {
            child.node_refs(out);
        }
    }

    /// Create the DOM node for one slot.
    fn create(document: &Document, slot: Slot<'_>) -> Result<Self, JsValue> {
        let dom: DomNode = match slot.node {
            Node::Text(value) => document.create_text_node(value).into(),
            Node::Style(css) => {
                let element = document.create_element("style")?;
                element.set_text_content(Some(css));
                element.into()
            }
            Node::Script(code) => {
                // Text content, not inner HTML: the JavaScript is never
                // parsed as markup.
                let element = document.create_element("script")?;
                element.set_text_content(Some(code));
                element.into()
            }
            Node::Element(spec) => document.create_element(&spec.tag)?.into(),
            // `slots` never yields fragments or key wrappers.
            _ => document.create_text_node("").into(),
        };
        let mut live = Self {
            id: slot.id,
            node: Node::Empty,
            dom,
            listeners: Vec::new(),
            children: Vec::new(),
        };
        if let Node::Element(spec) = slot.node {
            live.update_element(document, None, spec)?;
        }
        live.node = shallow(slot.node);
        Ok(live)
    }

    /// Update the DOM node in place. The caller has checked `compatible`.
    fn update(&mut self, document: &Document, node: &Node) -> Result<(), JsValue> {
        let old = std::mem::replace(&mut self.node, shallow(node));
        match (&old, node) {
            (Node::Text(old), Node::Text(new)) if old != new => {
                self.dom.set_node_value(Some(new));
            }
            (Node::Style(old), Node::Style(new)) if old != new => {
                self.dom.set_text_content(Some(new));
            }
            (Node::Element(old), Node::Element(new)) => {
                self.update_element(document, Some(old), new)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn update_element(
        &mut self,
        document: &Document,
        old: Option<&VElement>,
        new: &VElement,
    ) -> Result<(), JsValue> {
        let element: Element = self.dom.clone().dyn_into()?;
        let before = old.map(attributes).unwrap_or_default();
        let after = attributes(new);
        for name in before.keys() {
            if !after.contains_key(name) {
                element.remove_attribute(name)?;
            }
        }
        for (name, value) in &after {
            if before.get(name) != Some(value) {
                element.set_attribute(name, value)?;
            }
        }
        self.update_listeners(&element, &new.events)?;

        match &new.inner_html {
            Some(html) => {
                if old.and_then(|old| old.inner_html.as_ref()) != Some(html) {
                    element.set_inner_html(html);
                    self.children.clear();
                }
            }
            None => {
                if old.is_some_and(|old| old.inner_html.is_some()) {
                    element.set_inner_html("");
                }
                reconcile(document, &self.dom, &mut self.children, &new.children)?;
            }
        }
        // After the children: a `<select>` needs its options first.
        sync_form_state(&element, before.contains_key("checked"), &after)
    }

    fn update_listeners(
        &mut self,
        element: &Element,
        handlers: &[EventHandler],
    ) -> Result<(), JsValue> {
        let unchanged = self.listeners.len() == handlers.len()
            && self
                .listeners
                .iter()
                .zip(handlers)
                .all(|(listener, handler)| listener.same(handler));
        if unchanged {
            return Ok(());
        }
        for listener in self.listeners.drain(..) {
            listener.detach(&self.dom)?;
        }
        for handler in handlers {
            self.listeners.push(Listener::attach(element, handler)?);
        }
        Ok(())
    }
}

/// The node without its children, which [`Live::children`] tracks.
fn shallow(node: &Node) -> Node {
    match node {
        Node::Element(spec) => Node::Element(VElement {
            children: Vec::new(),
            events: Vec::new(),
            tag: spec.tag.clone(),
            attrs: spec.attrs.clone(),
            classes: spec.classes.clone(),
            styles: spec.styles.clone(),
            key: spec.key.clone(),
            node_ref: spec.node_ref.clone(),
            inner_html: spec.inner_html.clone(),
        }),
        other => other.clone(),
    }
}

/// An attribute only sets a form control's default; once the user has typed
/// or clicked, the property is what shows. A `value` or `checked` present in
/// the markup is therefore written to the property too. Controls without
/// them are left to the user.
fn sync_form_state(
    element: &Element,
    was_checked: bool,
    attrs: &std::collections::BTreeMap<&str, String>,
) -> Result<(), JsValue> {
    let tag = element.tag_name().to_ascii_lowercase();
    if !matches!(tag.as_str(), "input" | "textarea" | "select") {
        return Ok(());
    }
    // A file input's value cannot be set by script.
    let is_file = attrs
        .get("type")
        .is_some_and(|kind| kind.eq_ignore_ascii_case("file"));
    if let Some(value) = attrs.get("value") {
        let property = JsValue::from_str("value");
        let current = js_sys::Reflect::get(element, &property)?.as_string();
        if !is_file && current.as_deref() != Some(value) {
            js_sys::Reflect::set(element, &property, &JsValue::from_str(value))?;
        }
    }
    let checked = attrs.contains_key("checked");
    if tag == "input" && (checked || was_checked) {
        js_sys::Reflect::set(element, &"checked".into(), &JsValue::from_bool(checked))?;
    }
    Ok(())
}

/// Make the DOM children of `parent` show `children`, reusing what it can.
pub(crate) fn reconcile(
    document: &Document,
    parent: &DomNode,
    live: &mut Vec<Live>,
    children: &[Node],
) -> Result<(), JsValue> {
    let mut old: HashMap<String, VecDeque<Live>> = HashMap::new();
    for entry in live.drain(..) {
        old.entry(entry.id.clone()).or_default().push_back(entry);
    }
    let planned: Vec<(Slot<'_>, Option<Live>)> = slots(children)
        .into_iter()
        .map(|slot| {
            let reused = old.get_mut(&slot.id).and_then(|queue| {
                let fits = queue
                    .front()
                    .is_some_and(|entry| compatible(&entry.node, slot.node));
                fits.then(|| queue.pop_front()).flatten()
            });
            (slot, reused)
        })
        .collect();

    // Remove leftovers first so that survivors need as few moves as possible.
    // The listeners are dropped only afterwards: removing a focused element
    // fires `blur` synchronously.
    for entry in old.into_values().flatten() {
        parent.remove_child(&entry.dom)?;
    }

    for (index, (slot, reused)) in planned.into_iter().enumerate() {
        let entry = match reused {
            Some(mut entry) => {
                entry.update(document, slot.node)?;
                entry
            }
            None => Live::create(document, slot)?,
        };
        let current = parent.child_nodes().item(index as u32);
        if current.as_ref() != Some(&entry.dom) {
            parent.insert_before(&entry.dom, current.as_ref())?;
        }
        live.push(entry);
    }
    Ok(())
}
