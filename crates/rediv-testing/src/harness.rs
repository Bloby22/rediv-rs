//! The render harness: mount a component closure, query its tree,
//! fire user events, re-render.
//!
//! ```rust
//! use rediv_testing::{el, expect, render};
//! use std::cell::Cell;
//! use std::rc::Rc;
//!
//! let count = Rc::new(Cell::new(0));
//! let in_component = count.clone();
//! let mut screen = render(move || {
//!     let count = in_component.clone();
//!     el("button")
//!         .child(format!("Clicked {} times", count.get()))
//!         .on_click(move |_| count.set(count.get() + 1))
//!         .build()
//! });
//!
//! let button = screen.get_by_role_named("button", "Clicked 0 times");
//! screen.click(&button);
//! screen.click(&button); // same handle, path still valid after re-render
//! expect(&screen.get_by_role("button")).to_have_text_content("Clicked 2 times");
//! ```
//!
//! User events (`click`, `type_text`, …) fire handlers and then
//! re-render automatically, like React Testing Library's `act`.
//! [`Screen::dispatch_event`] is the raw form with no re-render, for
//! batching several events before one render.

use std::fmt;

use crate::query::{
    Element, RoleQuery, TextMatch, get_all_by_attr, get_all_by_class, get_all_by_id,
    get_all_by_label_text, get_all_by_placeholder, get_all_by_role, get_all_by_tag,
    get_all_by_test_id, get_all_by_text,
};
use crate::snapshot::{assert_snapshot, assert_snapshot_file, pretty};
use crate::vnode::{Event, Handler, IntoVNode, VElement, VNode};

/// One handler invocation recorded by the harness.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FiredEvent {
    /// Event kind, e.g. `"click"`.
    pub kind: String,
    /// Handler id, when the handler was registered with one.
    pub handler_id: Option<String>,
    /// Tag of the element the handler was attached to.
    pub tag: String,
    /// Path of that element in the tree at firing time.
    pub path: Vec<usize>,
    /// The synthetic event that was delivered.
    pub event: Event,
}

/// Why a user event could not be delivered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventError {
    /// The element handle's path no longer points at an element with
    /// the same tag — the tree changed shape; re-query.
    StaleElement {
        /// Tag the handle was created for.
        expected_tag: String,
        /// Path that no longer resolves.
        path: Vec<usize>,
    },
    /// The element (or an ancestor `fieldset`) is disabled.
    Disabled {
        /// Tag of the disabled element.
        tag: String,
    },
    /// The interaction does not apply to this element
    /// (e.g. typing into a `div`).
    NotApplicable {
        /// What was attempted.
        action: String,
        /// Tag it was attempted on.
        tag: String,
    },
}

impl fmt::Display for EventError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StaleElement { expected_tag, path } => write!(
                f,
                "element handle is stale: path {path:?} no longer points at a <{expected_tag}>; re-query after structural changes"
            ),
            Self::Disabled { tag } => {
                write!(f, "cannot interact with disabled <{tag}>")
            }
            Self::NotApplicable { action, tag } => {
                write!(f, "cannot {action} a <{tag}>")
            }
        }
    }
}

impl std::error::Error for EventError {}

/// A mounted component (or static tree) under test.
pub struct Screen<F = fn() -> VNode> {
    component: Option<F>,
    tree: VNode,
    fired: Vec<FiredEvent>,
    render_count: usize,
    focused_path: Option<Vec<usize>>,
}

/// Mount a component closure and render it once. The closure is
/// called again after every user event and on [`Screen::rerender`],
/// so it should read whatever state the handlers mutate (typically
/// `Rc<Cell<_>>` / `Rc<RefCell<_>>` captured by both sides).
pub fn render<F>(mut component: F) -> Screen<F>
where
    F: FnMut() -> VNode,
{
    let tree = component();
    Screen {
        component: Some(component),
        tree,
        fired: Vec::new(),
        render_count: 1,
        focused_path: None,
    }
}

/// Mount a static tree. Events mutate the tree in place (typing
/// updates `value`, clicking a checkbox toggles `checked`) and there
/// is no re-render, since there is no component to re-run.
pub fn render_tree(tree: impl IntoVNode) -> Screen {
    Screen {
        component: None,
        tree: tree.into_vnode(),
        fired: Vec::new(),
        render_count: 1,
        focused_path: None,
    }
}

impl<F> Screen<F>
where
    F: FnMut() -> VNode,
{
    /// The current tree.
    pub fn tree(&self) -> &VNode {
        &self.tree
    }

    /// How many times the component has rendered (1 after mount).
    pub fn render_count(&self) -> usize {
        self.render_count
    }

    /// Pretty-printed current tree, for debugging a failing test.
    pub fn debug(&self) -> String {
        pretty(&self.tree)
    }

    /// Print [`Screen::debug`] to stderr.
    pub fn print_debug(&self) {
        eprintln!("{}", self.debug());
    }

    /// Re-run the component (no-op for a static tree).
    pub fn rerender(&mut self) {
        if let Some(component) = &mut self.component {
            self.tree = component();
            self.render_count += 1;
        }
    }

    /// Run `action`, then re-render — the `act` wrapper for state
    /// changes that happen outside an event handler (a timer firing,
    /// a store update, …).
    pub fn act<R>(&mut self, action: impl FnOnce(&mut Self) -> R) -> R {
        let result = action(self);
        self.rerender();
        result
    }

    // ---- queries -------------------------------------------------
    // Thin delegations to crate::query against the current tree.

    /// All elements with matching text (deepest matches only).
    pub fn get_all_by_text(&self, matcher: impl Into<TextMatch>) -> Vec<Element> {
        get_all_by_text(&self.tree, matcher)
    }

    /// Exactly one element with matching text; panics with the tree.
    pub fn get_by_text(&self, matcher: impl Into<TextMatch>) -> Element {
        crate::query::get_by_text(&self.tree, matcher)
    }

    /// Zero or one element with matching text; panics on multiple.
    pub fn query_by_text(&self, matcher: impl Into<TextMatch>) -> Option<Element> {
        crate::query::query_by_text(&self.tree, matcher)
    }

    /// All elements matching a role query.
    pub fn get_all_by_role(&self, query: &RoleQuery) -> Vec<Element> {
        get_all_by_role(&self.tree, query)
    }

    /// Exactly one element with this role (hidden excluded).
    pub fn get_by_role(&self, role: &str) -> Element {
        crate::query::get_by_role(&self.tree, &RoleQuery::new(role))
    }

    /// Exactly one element with this role and accessible name.
    pub fn get_by_role_named(&self, role: &str, name: impl Into<TextMatch>) -> Element {
        crate::query::get_by_role(&self.tree, &RoleQuery::new(role).name(name))
    }

    /// Exactly one element matching a full role query.
    pub fn get_by_role_with(&self, query: &RoleQuery) -> Element {
        crate::query::get_by_role(&self.tree, query)
    }

    /// Zero or one element with this role; panics on multiple.
    pub fn query_by_role(&self, role: &str) -> Option<Element> {
        crate::query::query_by_role(&self.tree, &RoleQuery::new(role))
    }

    /// Zero or one element with this role and name; panics on multiple.
    pub fn query_by_role_named(&self, role: &str, name: impl Into<TextMatch>) -> Option<Element> {
        crate::query::query_by_role(&self.tree, &RoleQuery::new(role).name(name))
    }

    /// All controls with matching label text.
    pub fn get_all_by_label_text(&self, matcher: impl Into<TextMatch>) -> Vec<Element> {
        get_all_by_label_text(&self.tree, matcher)
    }

    /// Exactly one control with matching label text.
    pub fn get_by_label_text(&self, matcher: impl Into<TextMatch>) -> Element {
        crate::query::get_by_label_text(&self.tree, matcher)
    }

    /// Zero or one control with matching label text.
    pub fn query_by_label_text(&self, matcher: impl Into<TextMatch>) -> Option<Element> {
        crate::query::query_by_label_text(&self.tree, matcher)
    }

    /// All elements with matching placeholder.
    pub fn get_all_by_placeholder(&self, matcher: impl Into<TextMatch>) -> Vec<Element> {
        get_all_by_placeholder(&self.tree, matcher)
    }

    /// Exactly one element with matching placeholder.
    pub fn get_by_placeholder(&self, matcher: impl Into<TextMatch>) -> Element {
        crate::query::get_by_placeholder(&self.tree, matcher)
    }

    /// Zero or one element with matching placeholder.
    pub fn query_by_placeholder(&self, matcher: impl Into<TextMatch>) -> Option<Element> {
        crate::query::query_by_placeholder(&self.tree, matcher)
    }

    /// All elements with this `data-testid`.
    pub fn get_all_by_test_id(&self, test_id: &str) -> Vec<Element> {
        get_all_by_test_id(&self.tree, test_id)
    }

    /// Exactly one element with this `data-testid`.
    pub fn get_by_test_id(&self, test_id: &str) -> Element {
        crate::query::get_by_test_id(&self.tree, test_id)
    }

    /// Zero or one element with this `data-testid`.
    pub fn query_by_test_id(&self, test_id: &str) -> Option<Element> {
        crate::query::query_by_test_id(&self.tree, test_id)
    }

    /// All elements with this tag.
    pub fn get_all_by_tag(&self, tag: &str) -> Vec<Element> {
        get_all_by_tag(&self.tree, tag)
    }

    /// Exactly one element with this tag.
    pub fn get_by_tag(&self, tag: &str) -> Element {
        crate::query::get_by_tag(&self.tree, tag)
    }

    /// Zero or one element with this tag.
    pub fn query_by_tag(&self, tag: &str) -> Option<Element> {
        crate::query::query_by_tag(&self.tree, tag)
    }

    /// All elements with this class.
    pub fn get_all_by_class(&self, class: &str) -> Vec<Element> {
        get_all_by_class(&self.tree, class)
    }

    /// Exactly one element with this class.
    pub fn get_by_class(&self, class: &str) -> Element {
        crate::query::get_by_class(&self.tree, class)
    }

    /// Zero or one element with this class.
    pub fn query_by_class(&self, class: &str) -> Option<Element> {
        crate::query::query_by_class(&self.tree, class)
    }

    /// All elements with this `id`.
    pub fn get_all_by_id(&self, id: &str) -> Vec<Element> {
        get_all_by_id(&self.tree, id)
    }

    /// Exactly one element with this `id`.
    pub fn get_by_id(&self, id: &str) -> Element {
        crate::query::get_by_id(&self.tree, id)
    }

    /// Zero or one element with this `id`.
    pub fn query_by_id(&self, id: &str) -> Option<Element> {
        crate::query::query_by_id(&self.tree, id)
    }

    /// All elements with attribute `name`, optionally an exact value.
    pub fn get_all_by_attr(&self, name: &str, value: Option<&str>) -> Vec<Element> {
        get_all_by_attr(&self.tree, name, value)
    }

    // ---- presence / focus / snapshot ------------------------------

    /// Whether the handle still resolves in the current tree
    /// (same path, same tag). This is `to_be_in_document` for a
    /// virtual tree: there is no document, presence means the
    /// current render still contains it.
    pub fn check_in_document(&self, element: &Element) -> Result<(), String> {
        match self.locate(element.path()) {
            Some(current) if current.tag == element.tag() => Ok(()),
            _ => Err(format!(
                "expected element to be in the tree, but path {:?} no longer holds a <{}>:\n{}",
                element.path(),
                element.tag(),
                self.debug()
            )),
        }
    }

    /// Panicking form of [`Screen::check_in_document`].
    pub fn assert_in_document(&self, element: &Element) {
        if let Err(message) = self.check_in_document(element) {
            panic!("{message}");
        }
    }

    /// Whether the handle no longer resolves in the current tree.
    pub fn check_not_in_document(&self, element: &Element) -> Result<(), String> {
        match self.check_in_document(element) {
            Err(_) => Ok(()),
            Ok(()) => Err(format!(
                "expected element not to be in the tree, but it is:\n{}",
                self.debug()
            )),
        }
    }

    /// Panicking form of [`Screen::check_not_in_document`].
    pub fn assert_not_in_document(&self, element: &Element) {
        if let Err(message) = self.check_not_in_document(element) {
            panic!("{message}");
        }
    }

    /// Whether this element is the one last focused/clicked.
    pub fn has_focus(&self, element: &Element) -> bool {
        self.focused_path.as_deref() == Some(element.path())
    }

    /// Snapshot string of the current tree.
    pub fn snapshot(&self) -> String {
        pretty(&self.tree)
    }

    /// Assert the current tree matches an inline snapshot.
    pub fn assert_snapshot(&self, expected: &str) {
        assert_snapshot(&self.tree, expected);
    }

    /// Assert the current tree matches a file snapshot
    /// (see [`crate::snapshot::check_snapshot_file`] for update mode).
    pub fn assert_snapshot_file(&self, name: &str) {
        assert_snapshot_file(name, &self.tree);
    }

    // ---- fired-event log -------------------------------------------

    /// Every handler invocation so far, in order.
    pub fn fired_events(&self) -> &[FiredEvent] {
        &self.fired
    }

    /// Forget the fired-event log.
    pub fn clear_fired(&mut self) {
        self.fired.clear();
    }

    /// How many handlers fired for events of this kind.
    pub fn fired_count(&self, kind: &str) -> usize {
        self.fired.iter().filter(|fired| fired.kind == kind).count()
    }

    /// How many times the handler with this id fired.
    pub fn fired_handler_count(&self, handler_id: &str) -> usize {
        self.fired
            .iter()
            .filter(|fired| fired.handler_id.as_deref() == Some(handler_id))
            .count()
    }

    /// Assert a handler with this id fired at least once.
    pub fn assert_fired_handler(&self, handler_id: &str) {
        assert!(
            self.fired_handler_count(handler_id) > 0,
            "expected handler {handler_id:?} to have fired; fired so far: {:?}",
            self.fired
                .iter()
                .map(|fired| (fired.kind.as_str(), fired.handler_id.as_deref()))
                .collect::<Vec<_>>()
        );
    }

    /// Assert at least one handler fired for this event kind.
    pub fn assert_fired(&self, kind: &str) {
        assert!(
            self.fired_count(kind) > 0,
            "expected a {kind:?} handler to have fired; fired so far: {:?}",
            self.fired
                .iter()
                .map(|fired| &fired.kind)
                .collect::<Vec<_>>()
        );
    }

    // ---- events ----------------------------------------------------

    fn locate(&self, path: &[usize]) -> Option<&VElement> {
        let mut node = &self.tree;
        for &index in path {
            node = match node {
                VNode::Element(element) => element.children.get(index)?,
                VNode::Fragment(children) => children.get(index)?,
                VNode::Empty | VNode::Text(_) => return None,
            };
        }
        node.as_element()
    }

    fn locate_mut(&mut self, path: &[usize]) -> Option<&mut VElement> {
        let mut node = &mut self.tree;
        for &index in path {
            node = match node {
                VNode::Element(element) => element.children.get_mut(index)?,
                VNode::Fragment(children) => children.get_mut(index)?,
                VNode::Empty | VNode::Text(_) => return None,
            };
        }
        node.as_element_mut()
    }

    fn validate(&self, element: &Element) -> Result<(), EventError> {
        match self.locate(element.path()) {
            Some(current) if current.tag == element.tag() => Ok(()),
            _ => Err(EventError::StaleElement {
                expected_tag: element.tag().to_string(),
                path: element.path().to_vec(),
            }),
        }
    }

    fn is_disabled_in_tree(&self, path: &[usize]) -> bool {
        if self.locate(path).is_some_and(VElement::is_disabled) {
            return true;
        }
        // Ancestor <fieldset disabled> disables its controls.
        (1..path.len()).any(|len| {
            self.locate(&path[..len])
                .is_some_and(|ancestor| ancestor.tag == "fieldset" && ancestor.has_attr("disabled"))
        })
    }

    fn ancestor_form_path(&self, path: &[usize]) -> Option<Vec<usize>> {
        (0..path.len()).rev().find_map(|len| {
            let prefix = &path[..len];
            self.locate(prefix)
                .is_some_and(|ancestor| ancestor.tag == "form")
                .then(|| prefix.to_vec())
        })
    }

    /// Fire handlers for `event` on the element, with no re-render
    /// and no disabled check (the raw `fireEvent`). Returns how many
    /// handlers fired. Panics on a stale handle; see
    /// [`Screen::try_dispatch_event`].
    pub fn dispatch_event(&mut self, element: &Element, event: Event) -> usize {
        self.try_dispatch_event(element, event)
            .unwrap_or_else(|error| panic!("{error}"))
    }

    /// Fallible form of [`Screen::dispatch_event`].
    pub fn try_dispatch_event(
        &mut self,
        element: &Element,
        event: Event,
    ) -> Result<usize, EventError> {
        self.validate(element)?;
        Ok(self.dispatch_at(element.path(), event))
    }

    fn dispatch_at(&mut self, path: &[usize], event: Event) -> usize {
        let Some(current) = self.locate(path) else {
            return 0;
        };
        let tag = current.tag.clone();
        let handlers: Vec<Handler> = current.handlers_for(&event.kind).cloned().collect();
        let mut fired = 0;
        for handler in handlers {
            handler.fire(&event);
            self.fired.push(FiredEvent {
                kind: event.kind.clone(),
                handler_id: handler.id.clone(),
                tag: tag.clone(),
                path: path.to_vec(),
                event: event.clone(),
            });
            fired += 1;
        }
        fired
    }

    /// Fire an event and re-render. Returns handlers fired.
    pub fn fire_event(&mut self, element: &Element, event: Event) -> usize {
        let fired = self.dispatch_event(element, event);
        self.rerender();
        fired
    }

    /// Click an element: toggles checkbox/radio state, fires `click`
    /// (then `change` for checkbox/radio, `submit` on the ancestor
    /// form for submit buttons, and a forwarded click for labels),
    /// focuses focusable elements, and re-renders.
    /// Panics if the element is disabled or stale.
    pub fn click(&mut self, element: &Element) {
        self.try_click(element)
            .unwrap_or_else(|error| panic!("{error}\n\nTree:\n{}", self.debug()));
    }

    /// Fallible form of [`Screen::click`].
    pub fn try_click(&mut self, element: &Element) -> Result<(), EventError> {
        self.validate(element)?;
        if self.is_disabled_in_tree(element.path()) {
            return Err(EventError::Disabled {
                tag: element.tag().to_string(),
            });
        }
        self.click_inner(element.path());
        self.rerender();
        Ok(())
    }

    fn click_inner(&mut self, path: &[usize]) {
        let Some(current) = self.locate(path) else {
            return;
        };
        let tag = current.tag.clone();
        let input_type = current.attr("type").unwrap_or("").to_ascii_lowercase();
        let label_for = if tag == "label" {
            current.attr("for").map(str::to_string)
        } else {
            None
        };
        let is_checkbox = tag == "input" && input_type == "checkbox";
        let is_radio = tag == "input" && input_type == "radio";
        let is_submit = (tag == "input" && input_type == "submit")
            || (tag == "button"
                && (input_type == "submit" || input_type.is_empty())
                && self.ancestor_form_path(path).is_some());

        if is_focusable(self.locate(path).expect("validated")) {
            self.focused_path = Some(path.to_vec());
        }

        let mut checked_after = None;
        if is_checkbox {
            if let Some(element) = self.locate_mut(path) {
                if element.has_attr("checked") {
                    element.remove_attr("checked");
                    checked_after = Some(false);
                } else {
                    element.set_attr("checked", "");
                    checked_after = Some(true);
                }
            }
        } else if is_radio {
            let name = self
                .locate(path)
                .and_then(|element| element.attr("name").map(str::to_string));
            if let Some(name) = name {
                self.uncheck_radios(&name, path);
            }
            if let Some(element) = self.locate_mut(path) {
                element.set_attr("checked", "");
            }
            checked_after = Some(true);
        }

        let mut click_event = Event::new("click");
        click_event.checked = checked_after;
        self.dispatch_at(path, click_event);

        if let Some(checked) = checked_after {
            self.dispatch_at(path, Event::with_checked("change", checked));
        }
        if is_submit {
            if let Some(form_path) = self.ancestor_form_path(path) {
                self.dispatch_at(&form_path, Event::new("submit"));
            }
        }
        if let Some(control_id) = label_for {
            if let Some(control) = self.get_all_by_id(&control_id).into_iter().next() {
                let control_path = control.path().to_vec();
                if !self.is_disabled_in_tree(&control_path) {
                    self.click_inner(&control_path);
                }
            }
        }
    }

    fn uncheck_radios(&mut self, name: &str, except: &[usize]) {
        fn walk(node: &mut VNode, path: &mut Vec<usize>, name: &str, except: &[usize]) {
            match node {
                VNode::Element(element) => {
                    if element.tag == "input"
                        && element
                            .attr("type")
                            .is_some_and(|kind| kind.eq_ignore_ascii_case("radio"))
                        && element.attr("name") == Some(name)
                        && path.as_slice() != except
                    {
                        element.remove_attr("checked");
                    }
                    for (index, child) in element.children.iter_mut().enumerate() {
                        path.push(index);
                        walk(child, path, name, except);
                        path.pop();
                    }
                }
                VNode::Fragment(children) => {
                    for (index, child) in children.iter_mut().enumerate() {
                        path.push(index);
                        walk(child, path, name, except);
                        path.pop();
                    }
                }
                VNode::Empty | VNode::Text(_) => {}
            }
        }
        walk(&mut self.tree, &mut Vec::new(), name, except);
    }

    /// Type text into an input/textarea, one character at a time:
    /// `keydown`, `keypress`, value update, `input` (carrying the new
    /// value), `keyup` per character, then one re-render. Appends to
    /// the existing value. Panics if disabled, stale, or not typable.
    pub fn type_text(&mut self, element: &Element, text: &str) {
        self.try_type_text(element, text)
            .unwrap_or_else(|error| panic!("{error}\n\nTree:\n{}", self.debug()));
    }

    /// Fallible form of [`Screen::type_text`].
    pub fn try_type_text(&mut self, element: &Element, text: &str) -> Result<(), EventError> {
        self.validate(element)?;
        if self.is_disabled_in_tree(element.path()) {
            return Err(EventError::Disabled {
                tag: element.tag().to_string(),
            });
        }
        if !is_typable(self.locate(element.path()).expect("validated")) {
            return Err(EventError::NotApplicable {
                action: "type into".to_string(),
                tag: element.tag().to_string(),
            });
        }
        self.focused_path = Some(element.path().to_vec());
        for ch in text.chars() {
            let key = ch.to_string();
            self.dispatch_at(element.path(), Event::with_key("keydown", &key));
            self.dispatch_at(element.path(), Event::with_key("keypress", &key));
            let new_value = {
                let current = self
                    .locate_mut(element.path())
                    .expect("validated element still present");
                let mut value = current.value().unwrap_or_default();
                value.push(ch);
                current.set_attr("value", value.clone());
                value
            };
            self.dispatch_at(element.path(), Event::with_value("input", new_value));
            self.dispatch_at(element.path(), Event::with_key("keyup", &key));
        }
        self.rerender();
        Ok(())
    }

    /// Clear an input/textarea: value becomes empty, `input` and
    /// `change` fire, then re-render.
    pub fn clear(&mut self, element: &Element) {
        self.change(element, "");
    }

    /// Set a control's value and fire `input` then `change`
    /// (both carrying the value), then re-render. Works for inputs,
    /// textareas and selects.
    pub fn change(&mut self, element: &Element, value: &str) {
        self.try_change(element, value)
            .unwrap_or_else(|error| panic!("{error}\n\nTree:\n{}", self.debug()));
    }

    /// Fallible form of [`Screen::change`].
    pub fn try_change(&mut self, element: &Element, value: &str) -> Result<(), EventError> {
        self.validate(element)?;
        if self.is_disabled_in_tree(element.path()) {
            return Err(EventError::Disabled {
                tag: element.tag().to_string(),
            });
        }
        if !matches!(element.tag(), "input" | "textarea" | "select") {
            return Err(EventError::NotApplicable {
                action: "change the value of".to_string(),
                tag: element.tag().to_string(),
            });
        }
        if let Some(current) = self.locate_mut(element.path()) {
            current.set_attr("value", value);
        }
        self.dispatch_at(element.path(), Event::with_value("input", value));
        self.dispatch_at(element.path(), Event::with_value("change", value));
        self.rerender();
        Ok(())
    }

    /// Fire `keydown` (and submit the ancestor form on Enter in a
    /// text input, like a browser), then re-render.
    pub fn key_down(&mut self, element: &Element, key: &str) {
        self.validate(element)
            .unwrap_or_else(|error| panic!("{error}"));
        self.dispatch_at(element.path(), Event::with_key("keydown", key));
        if key == "Enter"
            && element.tag() == "input"
            && let Some(form_path) = self.ancestor_form_path(element.path())
        {
            self.dispatch_at(&form_path, Event::new("submit"));
        }
        self.rerender();
    }

    /// Fire `keyup`, then re-render.
    pub fn key_up(&mut self, element: &Element, key: &str) {
        self.validate(element)
            .unwrap_or_else(|error| panic!("{error}"));
        self.dispatch_at(element.path(), Event::with_key("keyup", key));
        self.rerender();
    }

    /// Focus an element: fires `focus`, records it for
    /// [`Screen::has_focus`], re-renders.
    pub fn focus(&mut self, element: &Element) {
        self.validate(element)
            .unwrap_or_else(|error| panic!("{error}"));
        self.focused_path = Some(element.path().to_vec());
        self.dispatch_at(element.path(), Event::new("focus"));
        self.rerender();
    }

    /// Blur an element: fires `blur`, clears focus, re-renders.
    pub fn blur(&mut self, element: &Element) {
        self.validate(element)
            .unwrap_or_else(|error| panic!("{error}"));
        if self.focused_path.as_deref() == Some(element.path()) {
            self.focused_path = None;
        }
        self.dispatch_at(element.path(), Event::new("blur"));
        self.rerender();
    }

    /// Submit the form this element is (or is inside): fires
    /// `submit` on the form, then re-renders.
    pub fn submit(&mut self, element: &Element) {
        self.validate(element)
            .unwrap_or_else(|error| panic!("{error}"));
        let form_path = if element.tag() == "form" {
            element.path().to_vec()
        } else {
            self.ancestor_form_path(element.path())
                .unwrap_or_else(|| panic!("element is not inside a <form>:\n{}", self.debug()))
        };
        self.dispatch_at(&form_path, Event::new("submit"));
        self.rerender();
    }
}

fn is_focusable(element: &VElement) -> bool {
    element.has_attr("tabindex")
        || matches!(element.tag.as_str(), "button" | "select" | "textarea")
        || (element.tag == "input"
            && !element
                .attr("type")
                .is_some_and(|kind| kind.eq_ignore_ascii_case("hidden")))
        || (element.tag == "a" && element.has_attr("href"))
}

fn is_typable(element: &VElement) -> bool {
    if element.has_attr("contenteditable") {
        return true;
    }
    match element.tag.as_str() {
        "textarea" => true,
        "input" => !matches!(
            element
                .attr("type")
                .unwrap_or("text")
                .to_ascii_lowercase()
                .as_str(),
            "checkbox" | "radio" | "button" | "submit" | "reset" | "file" | "hidden" | "range"
        ),
        _ => false,
    }
}
