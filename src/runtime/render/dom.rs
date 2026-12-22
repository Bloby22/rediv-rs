//! Browser DOM access helpers.

use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen::closure::Closure;
use web_sys::{
    AddEventListenerOptions, Document, Element as DomElement, Event, Node as DomNode, Text,
};

use crate::runtime::node::Node;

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

pub fn render_node(node: &Node) -> Result<DomNode, JsValue> {
    let mut listeners = Vec::new();
    let mut node_refs = Vec::new();
    let rendered = render_node_with(node, &mut listeners, &mut node_refs)?;
    for listener in listeners {
        listener.forget();
    }
    Ok(rendered)
}

pub(crate) fn render_node_with(
    node: &Node,
    listeners: &mut Vec<Closure<dyn FnMut(Event)>>,
    node_refs: &mut Vec<crate::runtime::node::NodeRef>,
) -> Result<DomNode, JsValue> {
    let document = document()?;
    match node {
        Node::Empty => Ok(document.create_text_node("").into()),
        Node::Text(value) => Ok(document.create_text_node(value).into()),
        Node::Fragment(children) => {
            let fragment = document.create_document_fragment();
            for child in children {
                fragment.append_child(&render_node_with(child, listeners, node_refs)?)?;
            }
            Ok(fragment.into())
        }
        Node::Keyed { node, .. } => render_node_with(node, listeners, node_refs),
        Node::Style(css) => {
            let element = document.create_element("style")?;
            element.set_inner_html(css);
            Ok(element.into())
        }
        Node::Script(code) => {
            // Text content, not inner HTML: the JavaScript is never
            // parsed as markup. The browser runs it when the element
            // is inserted into the document.
            let element = document.create_element("script")?;
            element.set_text_content(Some(code));
            Ok(element.into())
        }
        Node::Element(spec) => {
            let element = document.create_element(&spec.tag)?;
            for (name, value) in &spec.attrs {
                if name != "class" && name != "style" {
                    element.set_attribute(name, value)?;
                }
            }
            let mut classes = spec
                .attrs
                .iter()
                .rev()
                .find(|(name, _)| name == "class")
                .map(|(_, value)| {
                    value
                        .split_whitespace()
                        .map(str::to_owned)
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            classes.extend(spec.classes.iter().cloned());
            if !classes.is_empty() {
                element.set_attribute("class", &classes.join(" "))?;
            }
            let base_style = spec
                .attrs
                .iter()
                .rev()
                .find(|(name, _)| name == "style")
                .map(|(_, value)| value.as_str())
                .unwrap_or_default();
            let additional_styles = spec
                .styles
                .iter()
                .map(|(name, value)| format!("{name}:{value}"))
                .collect::<Vec<_>>()
                .join(";");
            let style = [base_style, &additional_styles]
                .into_iter()
                .filter(|value| !value.is_empty())
                .collect::<Vec<_>>()
                .join(";");
            if !style.is_empty() {
                element.set_attribute("style", &style)?;
            }
            if let Some(html) = &spec.inner_html {
                element.set_inner_html(html);
            } else {
                for child in &spec.children {
                    element.append_child(&render_node(child)?)?;
                }
            }
            if let Some(node_ref) = &spec.node_ref {
                *node_ref.borrow_mut() = Some(element.clone());
                node_refs.push(node_ref.clone());
            }
            for event_handler in &spec.events {
                let callback = event_handler.callback.clone();
                let closure = Closure::<dyn FnMut(Event)>::new(move |event| {
                    (*callback.borrow_mut())(event);
                });
                let options = AddEventListenerOptions::new();
                options.set_capture(event_handler.options.capture);
                options.set_once(event_handler.options.once);
                options.set_passive(event_handler.options.passive);
                element.add_event_listener_with_callback_and_add_event_listener_options(
                    &event_handler.name,
                    closure.as_ref().unchecked_ref(),
                    &options,
                )?;
                listeners.push(closure);
            }
            Ok(element.into())
        }
    }
}
