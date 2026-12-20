//! Browser integration (wasm32 with the `rediv` feature): the
//! [`link`] component, history helpers and popstate listening.
//!
//! The Rediv runtime only exposes `history::navigate` (pushState), so
//! the rest — reading `location`, replaceState, popstate — goes
//! through `js_sys::Reflect` on the global `window`, without a direct
//! web-sys dependency of our own.

use js_sys::{Array, Function, Reflect};
use rediv::prelude::{IntoNode, Node, el};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};

use crate::active::{ActiveMatch, is_active};
use crate::url::{Location, is_external_url};

fn window() -> Result<JsValue, JsValue> {
    let window = Reflect::get(&js_sys::global(), &JsValue::from_str("window"))?;
    if window.is_undefined() || window.is_null() {
        return Err(JsValue::from_str("browser window is unavailable"));
    }
    Ok(window)
}

fn get(object: &JsValue, key: &str) -> Result<JsValue, JsValue> {
    Reflect::get(object, &JsValue::from_str(key))
}

fn get_string(object: &JsValue, key: &str) -> Result<String, JsValue> {
    get(object, key)?
        .as_string()
        .ok_or_else(|| JsValue::from_str(&format!("{key} is not a string")))
}

fn call(object: &JsValue, method: &str, args: &Array) -> Result<JsValue, JsValue> {
    let function: Function = get(object, method)?.unchecked_into();
    Reflect::apply(&function, object, args)
}

fn log_error(error: &JsValue) {
    if let Ok(console) = get(&js_sys::global(), "console") {
        let _ = call(&console, "error", &Array::of1(error));
    }
}

/// The browser's current location: `pathname + search + hash`, parsed.
pub fn current_location() -> Result<Location, JsValue> {
    let location = get(&window()?, "location")?;
    let pathname = get_string(&location, "pathname")?;
    let search = get_string(&location, "search").unwrap_or_default();
    let hash = get_string(&location, "hash").unwrap_or_default();
    Ok(Location::parse(&format!("{pathname}{search}{hash}")))
}

/// Push `path` onto the browser history through the Rediv runtime,
/// then dispatch a synthetic `popstate` event so [`on_popstate`]
/// listeners (and anything else listening) re-render. The browser
/// itself does not fire `popstate` for pushState.
pub fn navigate(path: &str) -> Result<(), JsValue> {
    rediv::runtime::router::history::navigate(path)?;
    dispatch_popstate()
}

/// Replace the current browser history entry with `path`, then
/// dispatch a synthetic `popstate` like [`navigate`] does.
pub fn replace(path: &str) -> Result<(), JsValue> {
    let history = get(&window()?, "history")?;
    let args = Array::of3(
        &JsValue::NULL,
        &JsValue::from_str(""),
        &JsValue::from_str(path),
    );
    call(&history, "replaceState", &args)?;
    dispatch_popstate()
}

/// Go one entry back in the browser history. The browser fires a real
/// `popstate` for this.
pub fn back() -> Result<(), JsValue> {
    let history = get(&window()?, "history")?;
    call(&history, "back", &Array::new())?;
    Ok(())
}

/// Go one entry forward in the browser history.
pub fn forward() -> Result<(), JsValue> {
    let history = get(&window()?, "history")?;
    call(&history, "forward", &Array::new())?;
    Ok(())
}

fn dispatch_popstate() -> Result<(), JsValue> {
    let window = window()?;
    let constructor: Function = get(&window, "PopStateEvent")?.unchecked_into();
    let event = Reflect::construct(&constructor, &Array::of1(&JsValue::from_str("popstate")))?;
    call(&window, "dispatchEvent", &Array::of1(&event))?;
    Ok(())
}

/// Listen for `popstate`: browser back/forward, plus the synthetic
/// events [`navigate`] and [`replace`] dispatch. The callback receives
/// the new current location.
///
/// Keep the returned handle alive; dropping it (or calling
/// [`PopStateListener::unsubscribe`]) removes the listener.
pub fn on_popstate<F>(mut callback: F) -> Result<PopStateListener, JsValue>
where
    F: FnMut(Location) + 'static,
{
    let window = window()?;
    let closure = Closure::<dyn FnMut(JsValue)>::new(move |_event: JsValue| {
        if let Ok(location) = current_location() {
            callback(location);
        }
    });
    let args = Array::of2(
        &JsValue::from_str("popstate"),
        closure.as_ref().unchecked_ref(),
    );
    call(&window, "addEventListener", &args)?;
    Ok(PopStateListener {
        window,
        closure,
        active: true,
    })
}

/// Handle for a popstate listener registered with [`on_popstate`].
/// Dropping it unregisters the listener.
pub struct PopStateListener {
    window: JsValue,
    closure: Closure<dyn FnMut(JsValue)>,
    active: bool,
}

impl PopStateListener {
    /// Remove the listener now.
    pub fn unsubscribe(mut self) {
        self.remove();
    }

    /// Whether the listener is still registered.
    pub fn is_active(&self) -> bool {
        self.active
    }

    fn remove(&mut self) {
        if !self.active {
            return;
        }
        self.active = false;
        let args = Array::of2(
            &JsValue::from_str("popstate"),
            self.closure.as_ref().unchecked_ref(),
        );
        if let Err(error) = call(&self.window, "removeEventListener", &args) {
            log_error(&error);
        }
    }
}

impl Drop for PopStateListener {
    fn drop(&mut self) {
        self.remove();
    }
}

/// Options for [`link_with`] / [`nav_link_with`].
#[derive(Clone, Debug, Default)]
pub struct LinkOptions {
    class: Option<String>,
    active_class: Option<String>,
    active_match: ActiveMatch,
    target: Option<String>,
    rel: Option<String>,
    replace: bool,
    attrs: Vec<(String, String)>,
}

impl LinkOptions {
    /// Default options: prefix active matching, push navigation.
    pub fn new() -> LinkOptions {
        LinkOptions::default()
    }

    /// The `class` attribute.
    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.class = Some(class.into());
        self
    }

    /// A class added while the link is active at the current
    /// location (checked when the link renders).
    pub fn active_class(mut self, class: impl Into<String>) -> Self {
        self.active_class = Some(class.into());
        self
    }

    /// How activeness is decided; default [`ActiveMatch::Prefix`].
    pub fn active_match(mut self, mode: ActiveMatch) -> Self {
        self.active_match = mode;
        self
    }

    /// Shorthand for exact active matching.
    pub fn exact(mut self, exact: bool) -> Self {
        self.active_match = if exact {
            ActiveMatch::Exact
        } else {
            ActiveMatch::Prefix
        };
        self
    }

    /// The `target` attribute. Anything other than `_self` is left to
    /// the browser; `_blank` gets `rel="noopener noreferrer"` unless
    /// a `rel` was set explicitly.
    pub fn target(mut self, target: impl Into<String>) -> Self {
        self.target = Some(target.into());
        self
    }

    /// The `rel` attribute.
    pub fn rel(mut self, rel: impl Into<String>) -> Self {
        self.rel = Some(rel.into());
        self
    }

    /// Replace the current history entry instead of pushing.
    pub fn replace(mut self, replace: bool) -> Self {
        self.replace = replace;
        self
    }

    /// Any extra attribute. A `download` attribute makes the browser
    /// handle the click itself.
    pub fn attr(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.attrs.push((name.into(), value.into()));
        self
    }
}

/// A client-side link: an `<a href>` whose plain left-click is
/// intercepted — `preventDefault`, then pushState via [`navigate`] —
/// so the app re-renders instead of reloading.
///
/// The browser keeps the click when it is not a plain left-click
/// (middle or right button, Ctrl/Cmd/Shift/Alt held, or the event was
/// already default-prevented), when the target is external (another
/// origin, `mailto:`, …), fragment-only or empty, or — with
/// [`link_with`] — when a non-`_self` `target` or a `download`
/// attribute is set. An absolute URL on the same origin is treated as
/// internal and navigates to its path, query and fragment.
pub fn link(to: impl Into<String>, children: impl IntoNode) -> Node {
    link_with(to, LinkOptions::new(), children)
}

/// [`link`] with [`LinkOptions`].
pub fn link_with(to: impl Into<String>, options: LinkOptions, children: impl IntoNode) -> Node {
    let to = to.into();
    let mut classes: Vec<String> = Vec::new();
    if let Some(class) = &options.class {
        classes.push(class.clone());
    }
    if let Some(active_class) = &options.active_class {
        if let Ok(current) = current_location() {
            if is_active(&current.path, &to, options.active_match) {
                classes.push(active_class.clone());
            }
        }
    }

    let mut anchor = el("a").attr("href", to.clone());
    if !classes.is_empty() {
        anchor = anchor.class(classes.join(" "));
    }
    if let Some(target) = &options.target {
        anchor = anchor.attr("target", target.clone());
        if target == "_blank" && options.rel.is_none() {
            anchor = anchor.attr("rel", "noopener noreferrer");
        }
    }
    if let Some(rel) = &options.rel {
        anchor = anchor.attr("rel", rel.clone());
    }
    let mut has_download = false;
    for (name, value) in &options.attrs {
        if name == "download" {
            has_download = true;
        }
        anchor = anchor.attr(name.clone(), value.clone());
    }

    let replace_entry = options.replace;
    let target = options.target.clone();
    anchor
        .on("click", move |event| {
            let event_js: &JsValue = event.as_ref();
            if !should_intercept(event_js, &target, has_download) {
                return;
            }
            let Some(destination) = internal_destination(&to) else {
                return;
            };
            event.prevent_default();
            let result = if replace_entry {
                replace(&destination)
            } else {
                navigate(&destination)
            };
            if let Err(error) = result {
                log_error(&error);
            }
        })
        .child(children)
        .build()
}

/// A [`link`] that carries the `active` class while its target is the
/// current page (prefix matching, so section links stay lit on
/// sub-pages).
pub fn nav_link(to: impl Into<String>, children: impl IntoNode) -> Node {
    nav_link_with(to, LinkOptions::new(), children)
}

/// [`nav_link`] with options; an explicit `active_class` in the
/// options replaces the default `active`.
pub fn nav_link_with(to: impl Into<String>, options: LinkOptions, children: impl IntoNode) -> Node {
    let options = if options.active_class.is_none() {
        options.active_class("active")
    } else {
        options
    };
    link_with(to, options, children)
}

/// Whether a click is a plain left-click the router may take over.
fn should_intercept(event_js: &JsValue, target: &Option<String>, has_download: bool) -> bool {
    if has_download {
        return false;
    }
    if let Some(target) = target {
        if target != "_self" {
            return false;
        }
    }
    let flag = |key: &str| get(event_js, key).ok().and_then(|v| v.as_bool()) == Some(true);
    if flag("defaultPrevented")
        || flag("ctrlKey")
        || flag("metaKey")
        || flag("shiftKey")
        || flag("altKey")
    {
        return false;
    }
    // MouseEvent.button: 0 is the main (usually left) button. A
    // keyboard-activated click reports 0 too, which is what we want.
    match get(event_js, "button").ok().and_then(|v| v.as_f64()) {
        Some(button) => button == 0.0,
        None => true,
    }
}

/// The internal path to navigate to, or `None` when the browser
/// should handle the target itself.
fn internal_destination(to: &str) -> Option<String> {
    if to.is_empty() || to.starts_with('#') {
        return None;
    }
    if !is_external_url(to) {
        return Some(to.to_owned());
    }
    // Absolute or protocol-relative URL: internal only when it is on
    // this origin. The URL constructor resolves it against the
    // current page, which also handles the protocol-relative form.
    let window = window().ok()?;
    let location = get(&window, "location").ok()?;
    let href = get_string(&location, "href").ok()?;
    let origin = get_string(&location, "origin").ok()?;
    let constructor: Function = get(&window, "URL").ok()?.unchecked_into();
    let url = Reflect::construct(
        &constructor,
        &Array::of2(&JsValue::from_str(to), &JsValue::from_str(&href)),
    )
    .ok()?;
    if get_string(&url, "origin").ok()? != origin {
        return None;
    }
    let pathname = get_string(&url, "pathname").ok()?;
    let search = get_string(&url, "search").unwrap_or_default();
    let hash = get_string(&url, "hash").unwrap_or_default();
    Some(format!("{pathname}{search}{hash}"))
}
