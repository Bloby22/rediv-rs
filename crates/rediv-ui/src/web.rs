//! Rediv runtime integration (wasm32 + `rediv` feature): turn the
//! native component builders into runtime `Node`s via the `el(...)`
//! builder, with event handlers attached where they make sense.
//!
//! Every function builds the same [`ElementSpec`] the native HTML
//! renderer uses and converts it, so classes/attributes/ARIA cannot
//! drift between server-rendered and browser-rendered output.
//! Handlers are plain closures (`FnMut()`, `FnMut(String)`,
//! `FnMut(bool)`, `FnMut(usize)`) — no `web_sys` types leak into this
//! crate's API. As with the rest of Rediv, nodes snapshot their props
//! when built; re-render after state changes to reflect them.
//!
//! Honestly: this module is compile-checked for
//! `wasm32-unknown-unknown` in CI-style verification, but the crate's
//! test suite runs natively against the spec/HTML layer — the browser
//! behavior itself (focus trapping in the modal, checkbox
//! `indeterminate` property, tooltip positioning on scroll) is not
//! covered and partly not implemented; see the README.

use std::cell::RefCell;
use std::rc::Rc;

use rediv::runtime::node::{El, Node, el, style_node, text};

use crate::components::{Alert, Avatar, Badge, Button, Card, Divider, Progress, Skeleton, Spinner};
use crate::form::{Checkbox, Field, Input, Select, Switch, Textarea};
use crate::html::{Child, ElementSpec};
use crate::navigation::{Accordion, Breadcrumb, Pagination, Tabs, Tooltip};
use crate::overlay::{Modal, ToastQueue};
use crate::theme::Theme;

/// Convert any [`ElementSpec`] into a runtime `Node`. This is the
/// escape hatch for specs you built or amended yourself.
pub fn node(spec: &ElementSpec) -> Node {
    spec_to_el(spec).build()
}

fn spec_to_el(spec: &ElementSpec) -> El {
    spec_to_el_mapped(spec, &mut |_, element| element)
}

/// Convert a spec tree, letting `map` decorate elements on the way
/// (used to attach handlers to specific descendants — tab buttons,
/// toast dismiss buttons, the modal backdrop — identified by class
/// and `data-*` attributes).
fn spec_to_el_mapped(spec: &ElementSpec, map: &mut dyn FnMut(&ElementSpec, El) -> El) -> El {
    let mut element = el(spec.tag().to_string());
    for class in spec.classes() {
        element = element.class(class.clone());
    }
    for (name, value) in spec.attrs() {
        element = match value {
            Some(value) => element.attr(name.clone(), value.clone()),
            None => element.bool_attr(name.clone(), true),
        };
    }
    for child in spec.children() {
        element = match child {
            Child::Text(content) => element.child(text(content.clone())),
            Child::Element(child) => element.child(spec_to_el_mapped(child, map).build()),
        };
    }
    map(spec, element)
}

fn shared<F>(handler: F) -> Rc<RefCell<F>> {
    Rc::new(RefCell::new(handler))
}

/// The theme stylesheet as a `<style>` node, to render at the root of
/// your app. For a one-time injection instead, see [`install_styles`].
pub fn stylesheet_node(theme: &Theme) -> Node {
    style_node(theme.stylesheet())
}

/// Inject the theme stylesheet into the document as
/// `<style id="rediv-ui">`, replacing any previous injection.
pub fn install_styles(theme: &Theme) -> Result<(), String> {
    rediv::runtime::css::inject_style("rediv-ui", &theme.stylesheet())
        .map_err(|_| "failed to inject the rediv-ui stylesheet".to_string())
}

/// A button node; `on_click` runs on click. A disabled or loading
/// button does not fire click events in the browser.
pub fn button(props: &Button, mut on_click: impl FnMut() + 'static) -> Node {
    spec_to_el(&props.spec())
        .on("click", move |_| on_click())
        .build()
}

/// A badge node.
pub fn badge(props: &Badge) -> Node {
    node(&props.spec())
}

/// An alert node; when the alert is dismissible, its close button
/// calls `on_dismiss`.
pub fn alert(props: &Alert, on_dismiss: impl FnMut() + 'static) -> Node {
    let on_dismiss = shared(on_dismiss);
    spec_to_el_mapped(&props.spec(), &mut |spec, element| {
        if spec.has_class("alert-close") {
            let on_dismiss = on_dismiss.clone();
            element.on("click", move |_| on_dismiss.borrow_mut()())
        } else {
            element
        }
    })
    .build()
}

/// A card node.
pub fn card(props: &Card) -> Node {
    node(&props.spec())
}

/// An avatar node.
pub fn avatar(props: &Avatar) -> Node {
    node(&props.spec())
}

/// A progress bar node.
pub fn progress(props: &Progress) -> Node {
    node(&props.spec())
}

/// A spinner node.
pub fn spinner(props: &Spinner) -> Node {
    node(&props.spec())
}

/// A skeleton placeholder node.
pub fn skeleton(props: &Skeleton) -> Node {
    node(&props.spec())
}

/// A divider node.
pub fn divider(props: &Divider) -> Node {
    node(&props.spec())
}

/// An input node bound to `on_value`, called with the new value on
/// every `input` event (the runtime's `bind_value`).
pub fn input(props: &Input, on_value: impl FnMut(String) + 'static) -> Node {
    let mut spec = props.spec();
    spec.remove_attr("value");
    spec_to_el(&spec)
        .bind_value(props.value_str().unwrap_or_default(), on_value)
        .build()
}

/// A textarea node bound to `on_value`, like [`input`].
pub fn textarea(props: &Textarea, on_value: impl FnMut(String) + 'static) -> Node {
    // bind_value sets the value attribute; the spec's text child would
    // fight it, so rebuild without children by dropping the text.
    let mut spec = props.spec();
    spec.remove_attr("value");
    let spec = strip_text_children(spec);
    spec_to_el(&spec)
        .bind_value(props.value_str().unwrap_or_default(), on_value)
        .build()
}

/// A select node; `on_value` receives the chosen option's value.
/// Uses the runtime's `bind_value` (`input` event, which selects fire
/// in modern browsers alongside `change`).
pub fn select(props: &Select, on_value: impl FnMut(String) + 'static) -> Node {
    spec_to_el(&props.spec())
        .bind_value(props.selected_value().unwrap_or_default(), on_value)
        .build()
}

/// A checkbox node (label-wrapped when the props have a label);
/// `on_checked` receives the new checked state on `change`.
pub fn checkbox(props: &Checkbox, on_checked: impl FnMut(bool) + 'static) -> Node {
    let mut input_spec = props.input_spec();
    input_spec.remove_attr("checked");
    let input = spec_to_el(&input_spec)
        .bind_checked(props.is_checked(), on_checked)
        .build();
    match props.label_str() {
        Some(label) => el("label")
            .class("checkbox")
            .child(input)
            .child(
                el("span")
                    .class("checkbox-label")
                    .child(text(label.to_string()))
                    .build(),
            )
            .build(),
        None => input,
    }
}

/// A switch node; `on_toggle` receives the new on/off state.
pub fn switch(props: &Switch, mut on_toggle: impl FnMut(bool) + 'static) -> Node {
    let next = !props.is_checked();
    spec_to_el(&props.spec())
        .on("click", move |_| on_toggle(next))
        .build()
}

/// A labelled field node around an already-built control node. The
/// hint/error wiring comes from the [`Field`] spec, but the control
/// inside is yours — build it with [`input`] and friends so its
/// handlers survive. Note the spec's own control element is replaced
/// by `control`, so give the control the field's id yourself.
pub fn field(props: &Field, control: Node) -> Node {
    // The spec tree is: div.field > label, control, hint?, error?.
    // Keep the label/hint/error from the spec and swap the spec's
    // control subtree for the live node with its handlers.
    let spec = props.spec();
    let mut field_el = el("div").class(spec.class_string());
    let mut control = Some(control);
    for child in spec.children() {
        if let Child::Element(child) = child {
            if child.has_class("field-label")
                || child.has_class("field-hint")
                || child.has_class("field-error")
            {
                field_el = field_el.child(node(child));
            } else if let Some(control_node) = control.take() {
                field_el = field_el.child(control_node);
            }
        }
    }
    field_el.build()
}

fn strip_text_children(spec: ElementSpec) -> ElementSpec {
    // Rebuild the spec without text children (used for textarea, whose
    // value is bound through the attribute instead).
    let mut rebuilt = ElementSpec::new(spec.tag().to_string());
    if !spec.classes().is_empty() {
        rebuilt = rebuilt.class(spec.class_string());
    }
    for (name, value) in spec.attrs() {
        rebuilt = match value {
            Some(value) => rebuilt.attr(name.clone(), value.clone()),
            None => rebuilt.bool_attr(name.clone(), true),
        };
    }
    for child in spec.children() {
        if let Child::Element(child) = child {
            rebuilt = rebuilt.child((**child).clone());
        }
    }
    rebuilt
}

/// A breadcrumb node.
pub fn breadcrumb(props: &Breadcrumb) -> Node {
    node(&props.spec())
}

/// A tab list node; clicking a tab calls `on_select` with its index.
/// Keyboard navigation is yours to wire: feed key names to your
/// [`TabsState`](crate::TabsState) and re-render.
pub fn tabs(props: &Tabs, on_select: impl FnMut(usize) + 'static) -> Node {
    let on_select = shared(on_select);
    spec_to_el_mapped(&props.spec(), &mut |spec, element| {
        if spec.has_class("tab") {
            if let Some(Some(index)) = spec.attr_value("data-index") {
                if let Ok(index) = index.parse::<usize>() {
                    let on_select = on_select.clone();
                    return element.on("click", move |_| on_select.borrow_mut()(index));
                }
            }
        }
        element
    })
    .build()
}

/// An accordion node; clicking a trigger calls `on_toggle` with its
/// section index.
pub fn accordion(props: &Accordion, on_toggle: impl FnMut(usize) + 'static) -> Node {
    let on_toggle = shared(on_toggle);
    spec_to_el_mapped(&props.spec(), &mut |spec, element| {
        if spec.has_class("accordion-trigger") {
            if let Some(Some(index)) = spec.attr_value("data-index") {
                if let Ok(index) = index.parse::<usize>() {
                    let on_toggle = on_toggle.clone();
                    return element.on("click", move |_| on_toggle.borrow_mut()(index));
                }
            }
        }
        element
    })
    .build()
}

/// A pagination node; clicking a page (or prev/next) calls `on_page`
/// with the target page number. Disabled prev/next buttons do not
/// fire. In href-pattern mode the links navigate normally and
/// `on_page` still fires first.
pub fn pagination(props: &Pagination, on_page: impl FnMut(u32) + 'static) -> Node {
    let on_page = shared(on_page);
    spec_to_el_mapped(&props.spec(), &mut |spec, element| {
        if spec.has_class("page-link") {
            if let Some(Some(page)) = spec.attr_value("data-page") {
                if let Ok(page) = page.parse::<u32>() {
                    let on_page = on_page.clone();
                    return element.on("click", move |_| on_page.borrow_mut()(page));
                }
            }
        }
        element
    })
    .build()
}

/// A tooltip element node. Pair with a trigger via
/// [`Tooltip::wrap`](crate::Tooltip::wrap) + [`node`] for CSS hover.
pub fn tooltip(props: &Tooltip) -> Node {
    node(&props.spec())
}

/// A modal node. Clicking the backdrop or the close button calls
/// `on_close`; clicks inside the dialog do not reach the backdrop
/// handler. Escape-key handling and focus trapping are not wired —
/// drive [`ModalState`](crate::ModalState) from your own key handler.
pub fn modal(props: &Modal, on_close: impl FnMut() + 'static) -> Node {
    let on_close = shared(on_close);
    spec_to_el_mapped(&props.spec(), &mut |spec, element| {
        if spec.has_class("modal-backdrop") || spec.has_class("modal-close") {
            let on_close = on_close.clone();
            element.on("click", move |_| on_close.borrow_mut()())
        } else if spec.has_class("modal") {
            element.on("click", |event| event.stop_propagation())
        } else {
            element
        }
    })
    .build()
}

/// A toast region node; each dismiss button calls `on_dismiss` with
/// the toast id. Expiry ticking is yours: call
/// [`ToastQueue::expire`] from a timer and re-render.
pub fn toast_region(queue: &ToastQueue, on_dismiss: impl FnMut(u64) + 'static) -> Node {
    let on_dismiss = shared(on_dismiss);
    spec_to_el_mapped(&queue.spec(), &mut |spec, element| {
        if spec.has_class("toast-close") {
            if let Some(Some(id)) = spec.attr_value("data-dismiss") {
                if let Ok(id) = id.parse::<u64>() {
                    let on_dismiss = on_dismiss.clone();
                    return element.on("click", move |_| on_dismiss.borrow_mut()(id));
                }
            }
        }
        element
    })
    .build()
}
