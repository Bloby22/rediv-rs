//! Rediv DOM helpers (wasm32, `rediv` feature): build input, textarea,
//! select and checkbox nodes bound to a form field, plus error text and a
//! submit-wired `<form>` element.
//!
//! Helpers snapshot the field's value and errors when the node is built;
//! re-render after state changes (as with the rest of Rediv) to reflect
//! them. Controls get `name`/`id` from the field name, `aria-invalid`, and
//! `aria-describedby="{name}-error"` while an error is shown, matching the
//! id [`error_text`] renders.

use std::cell::RefCell;
use std::rc::Rc;

use rediv::runtime::node::{El, Node, el, text};

use crate::form::{Form, FormErrors, Submitted};

/// A form shared between event handlers and render code.
pub type SharedForm = Rc<RefCell<Form>>;

/// Wrap a form for use with the node helpers.
pub fn shared(form: Form) -> SharedForm {
    Rc::new(RefCell::new(form))
}

fn error_id(name: &str) -> String {
    format!("{name}-error")
}

/// Whether the field currently shows errors (touched and invalid).
fn showing_errors(form: &SharedForm, name: &str) -> bool {
    form.borrow()
        .get(name)
        .map(|field| field.show_errors())
        .unwrap_or(false)
}

/// Common control attributes: name, id, aria state, required.
fn control_attrs(control: El, form: &SharedForm, name: &str) -> El {
    let (required, invalid) = {
        let form = form.borrow();
        match form.get(name) {
            Some(field) => (field.is_required(), field.show_errors()),
            None => (false, false),
        }
    };
    let control = control
        .attr("name", name)
        .attr("id", name)
        .attr("aria-invalid", if invalid { "true" } else { "false" })
        .bool_attr("required", required);
    if invalid {
        control.attr("aria-describedby", error_id(name))
    } else {
        control
    }
}

fn value_setter(form: &SharedForm, name: &str) -> impl FnMut(String) + 'static {
    let form = form.clone();
    let name = name.to_string();
    move |value| {
        form.borrow_mut().set_value(&name, value);
    }
}

fn with_blur(control: El, form: &SharedForm, name: &str) -> El {
    let form = form.clone();
    let name = name.to_string();
    control.on("blur", move |_| {
        form.borrow_mut().blur(&name);
    })
}

/// An `<input>` of the given type (`"text"`, `"email"`, `"password"`,
/// `"number"`, `"date"`, …) bound to the field via `bind_value`.
pub fn input(form: &SharedForm, name: &str, input_type: &str) -> Node {
    let value = form.borrow().value(name).unwrap_or_default().to_string();
    let control = el("input")
        .attr("type", input_type)
        .bind_value(value, value_setter(form, name));
    with_blur(control_attrs(control, form, name), form, name).build()
}

/// A text `<input>` bound to the field.
pub fn text_input(form: &SharedForm, name: &str) -> Node {
    input(form, name, "text")
}

/// An email `<input>` bound to the field.
pub fn email_input(form: &SharedForm, name: &str) -> Node {
    input(form, name, "email")
}

/// A password `<input>` bound to the field.
pub fn password_input(form: &SharedForm, name: &str) -> Node {
    input(form, name, "password")
}

/// A `<textarea>` bound to the field. The current value is the element's
/// text content, which is how the Rediv renderer applies it.
pub fn textarea(form: &SharedForm, name: &str) -> Node {
    let value = form.borrow().value(name).unwrap_or_default().to_string();
    let control = el("textarea")
        .bind_value(value.clone(), value_setter(form, name))
        .child(text(value));
    with_blur(control_attrs(control, form, name), form, name).build()
}

/// A `<select>` bound to the field, from `(value, label)` options. The
/// option matching the field value is marked `selected`.
pub fn select(form: &SharedForm, name: &str, options: &[(&str, &str)]) -> Node {
    let value = form.borrow().value(name).unwrap_or_default().to_string();
    let mut control = el("select").bind_value(value.clone(), value_setter(form, name));
    for (option_value, label) in options {
        control = control.child(
            el("option")
                .attr("value", *option_value)
                .bool_attr("selected", *option_value == value)
                .child(text(*label))
                .build(),
        );
    }
    with_blur(control_attrs(control, form, name), form, name).build()
}

/// A checkbox `<input>` bound to the field via `bind_checked`. Pair it
/// with a [`crate::Form::checkbox`] field.
pub fn checkbox(form: &SharedForm, name: &str) -> Node {
    let checked = form
        .borrow()
        .get(name)
        .map(|field| field.checked())
        .unwrap_or(false);
    let setter_form = form.clone();
    let setter_name = name.to_string();
    let control = el("input")
        .attr("type", "checkbox")
        .bind_checked(checked, move |checked| {
            setter_form.borrow_mut().set_checked(&setter_name, checked);
        });
    with_blur(control_attrs(control, form, name), form, name).build()
}

/// The field's first shown error as `<p id="{name}-error" role="alert">`,
/// or an empty node when there is nothing to show (untouched or valid).
pub fn error_text(form: &SharedForm, name: &str) -> Node {
    if !showing_errors(form, name) {
        return Node::empty();
    }
    let message = form
        .borrow()
        .get(name)
        .and_then(|field| field.first_error().map(str::to_string))
        .unwrap_or_default();
    el("p")
        .attr("id", error_id(name))
        .attr("role", "alert")
        .class("rediv-form-error")
        .child(text(message))
        .build()
}

/// A `<label for="{name}">` for the field's control.
pub fn label(name: &str, label_text: &str) -> Node {
    el("label")
        .attr("for", name)
        .child(text(label_text))
        .build()
}

/// A `<form novalidate>` element whose submit event is prevented and routed
/// through [`Form::submit`]: the callback receives the submitted values or
/// the recorded errors. Add children with `.child(...)`, then `.build()`.
/// `novalidate` keeps the browser's own bubbles out of the way so the
/// form's validators are the single source of truth.
pub fn submit_form<F>(form: &SharedForm, mut on_result: F) -> El
where
    F: FnMut(Result<Submitted, FormErrors>) + 'static,
{
    let form = form.clone();
    el("form")
        .bool_attr("novalidate", true)
        .on("submit", move |event| {
            event.prevent_default();
            let result = form.borrow_mut().submit();
            on_result(result);
        })
}
