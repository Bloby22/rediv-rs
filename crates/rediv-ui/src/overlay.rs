//! Overlays: [`Modal`] with [`ModalState`] dismissal logic, and a
//! [`ToastQueue`] with expiry driven by an injected clock.
//!
//! Time is always passed in as milliseconds (`now_ms`) — the queue
//! never reads a clock itself, so expiry is deterministic in tests
//! and works the same natively and in the browser.

use crate::common::classes;
use crate::components::AlertKind;
use crate::html::ElementSpec;

/// Open/closed state for a modal dialog, including which dismissal
/// gestures are allowed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModalState {
    open: bool,
    close_on_escape: bool,
    close_on_backdrop: bool,
}

impl Default for ModalState {
    fn default() -> ModalState {
        ModalState::new()
    }
}

impl ModalState {
    /// A closed modal that closes on Escape and backdrop click.
    pub fn new() -> ModalState {
        ModalState {
            open: false,
            close_on_escape: true,
            close_on_backdrop: true,
        }
    }

    /// Start open.
    pub fn open_initially(mut self) -> ModalState {
        self.open = true;
        self
    }

    /// Allow or forbid closing with the Escape key.
    pub fn close_on_escape(mut self, close_on_escape: bool) -> ModalState {
        self.close_on_escape = close_on_escape;
        self
    }

    /// Allow or forbid closing by clicking the backdrop.
    pub fn close_on_backdrop(mut self, close_on_backdrop: bool) -> ModalState {
        self.close_on_backdrop = close_on_backdrop;
        self
    }

    /// Whether the modal is open.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Open the modal.
    pub fn open(&mut self) {
        self.open = true;
    }

    /// Close the modal.
    pub fn close(&mut self) {
        self.open = false;
    }

    /// Flip open/closed; returns the new state.
    pub fn toggle(&mut self) -> bool {
        self.open = !self.open;
        self.open
    }

    /// Handle a key by its `KeyboardEvent.key` name. `"Escape"`
    /// closes when allowed; returns true when the key closed the
    /// modal (so the caller can `preventDefault`).
    pub fn handle_key(&mut self, key: &str) -> bool {
        if key == "Escape" && self.open && self.close_on_escape {
            self.open = false;
            true
        } else {
            false
        }
    }

    /// Handle a click on the backdrop (not the dialog itself).
    /// Returns true when it closed the modal.
    pub fn handle_backdrop_click(&mut self) -> bool {
        if self.open && self.close_on_backdrop {
            self.open = false;
            true
        } else {
            false
        }
    }
}

/// A modal dialog: backdrop plus a `role="dialog"` box with
/// `aria-modal="true"`, labelled by its title. Closed modals render
/// with the `hidden` attribute so they can stay in the tree. The
/// close button carries class `modal-close`; the wasm bridge wires
/// backdrop/close clicks to your handler.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Modal {
    title: String,
    body: Option<String>,
    footer: Option<String>,
    open: bool,
    id: String,
    close_label: String,
    extra_class: Option<String>,
}

impl Modal {
    /// A closed modal with this title, base id `"modal"`.
    pub fn new(title: impl Into<String>) -> Modal {
        Modal {
            title: title.into(),
            body: None,
            footer: None,
            open: false,
            id: "modal".to_string(),
            close_label: "Close".to_string(),
            extra_class: None,
        }
    }

    /// Set the body text.
    pub fn body(mut self, body: impl Into<String>) -> Modal {
        self.body = Some(body.into());
        self
    }

    /// Set the footer text (e.g. a hint; action buttons are yours to
    /// add in your own markup around this).
    pub fn footer(mut self, footer: impl Into<String>) -> Modal {
        self.footer = Some(footer.into());
        self
    }

    /// Render open (`true`) or hidden (`false`, the default).
    pub fn open(mut self, open: bool) -> Modal {
        self.open = open;
        self
    }

    /// Take the open flag from a [`ModalState`].
    pub fn state(mut self, state: &ModalState) -> Modal {
        self.open = state.is_open();
        self
    }

    /// Set the base id; the title gets `"{id}-title"`.
    pub fn id(mut self, id: impl Into<String>) -> Modal {
        self.id = id.into();
        self
    }

    /// Set the close button's `aria-label` (default `"Close"`).
    pub fn close_label(mut self, close_label: impl Into<String>) -> Modal {
        self.close_label = close_label.into();
        self
    }

    /// Add extra classes to the dialog box.
    pub fn class(mut self, class: impl Into<String>) -> Modal {
        self.extra_class = Some(class.into());
        self
    }

    /// Whether this modal renders open.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// The element description.
    pub fn spec(&self) -> ElementSpec {
        let title_id = format!("{}-title", self.id);
        let mut dialog = ElementSpec::new("div")
            .class(classes(&[
                "modal",
                self.extra_class.as_deref().unwrap_or(""),
            ]))
            .attr("role", "dialog")
            .attr("aria-modal", "true")
            .attr("aria-labelledby", &title_id)
            .child(
                ElementSpec::new("div")
                    .class("modal-header")
                    .child(
                        ElementSpec::new("h2")
                            .class("modal-title")
                            .attr("id", &title_id)
                            .text(self.title.clone()),
                    )
                    .child(
                        ElementSpec::new("button")
                            .class("modal-close")
                            .attr("type", "button")
                            .attr("aria-label", &self.close_label)
                            .text("×"),
                    ),
            );
        if let Some(body) = &self.body {
            dialog = dialog.child(
                ElementSpec::new("div")
                    .class("modal-body")
                    .child(ElementSpec::new("p").text(body.clone())),
            );
        }
        if let Some(footer) = &self.footer {
            dialog = dialog.child(
                ElementSpec::new("div")
                    .class("modal-footer")
                    .text(footer.clone()),
            );
        }
        ElementSpec::new("div")
            .class("modal-backdrop")
            .bool_attr("hidden", !self.open)
            .child(dialog)
    }

    /// Render to an HTML string.
    pub fn to_html(&self) -> String {
        self.spec().to_html()
    }
}

/// The default toast lifetime: 5 seconds.
pub const DEFAULT_TOAST_TTL_MS: u64 = 5_000;

/// One toast notification in a [`ToastQueue`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Toast {
    /// Queue-unique id, starting at 1 and never reused.
    pub id: u64,
    /// Kind (accent color and ARIA role).
    pub kind: AlertKind,
    /// Optional bold title line.
    pub title: Option<String>,
    /// The message text.
    pub message: String,
    /// When it was pushed, in the caller's millisecond clock.
    pub created_at_ms: u64,
    /// Lifetime in milliseconds; `None` is sticky (never expires).
    pub ttl_ms: Option<u64>,
}

impl Toast {
    /// When this toast expires, or `None` for a sticky toast.
    pub fn expires_at_ms(&self) -> Option<u64> {
        self.ttl_ms
            .map(|ttl| self.created_at_ms.saturating_add(ttl))
    }

    /// Whether the toast has expired at `now_ms` (expiry is inclusive:
    /// at exactly `created + ttl` it is gone).
    pub fn is_expired(&self, now_ms: u64) -> bool {
        self.expires_at_ms()
            .is_some_and(|expires| now_ms >= expires)
    }

    fn spec(&self) -> ElementSpec {
        let mut body = ElementSpec::new("div").class("toast-body");
        if let Some(title) = &self.title {
            body = body.child(
                ElementSpec::new("strong")
                    .class("toast-title")
                    .text(title.clone()),
            );
        }
        body = body.child(
            ElementSpec::new("span")
                .class("toast-message")
                .text(self.message.clone()),
        );
        ElementSpec::new("div")
            .class(format!("toast toast-{}", self.kind.as_str()))
            .attr("role", self.kind.role())
            .attr("data-toast-id", self.id)
            .child(body)
            .child(
                ElementSpec::new("button")
                    .class("toast-close")
                    .attr("type", "button")
                    .attr("aria-label", "Dismiss")
                    .attr("data-dismiss", self.id)
                    .text("×"),
            )
    }
}

/// A bounded queue of toasts. Pushing past the capacity drops the
/// oldest toast. Expiry is driven by [`ToastQueue::expire`] with an
/// injected `now_ms`, so the caller decides the tick (a timer in the
/// browser, a loop in tests).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToastQueue {
    toasts: Vec<Toast>,
    next_id: u64,
    capacity: usize,
}

impl Default for ToastQueue {
    fn default() -> ToastQueue {
        ToastQueue::new()
    }
}

impl ToastQueue {
    /// An empty queue holding at most 5 toasts.
    pub fn new() -> ToastQueue {
        ToastQueue::with_capacity(5)
    }

    /// An empty queue holding at most `capacity` toasts (at least 1).
    pub fn with_capacity(capacity: usize) -> ToastQueue {
        ToastQueue {
            toasts: Vec::new(),
            next_id: 1,
            capacity: capacity.max(1),
        }
    }

    /// Push a toast with the default 5-second lifetime. Returns its id.
    pub fn push(&mut self, kind: AlertKind, message: impl Into<String>, now_ms: u64) -> u64 {
        self.push_with_ttl(kind, message, now_ms, Some(DEFAULT_TOAST_TTL_MS))
    }

    /// Push a toast with an explicit lifetime (`None` = sticky).
    pub fn push_with_ttl(
        &mut self,
        kind: AlertKind,
        message: impl Into<String>,
        now_ms: u64,
        ttl_ms: Option<u64>,
    ) -> u64 {
        self.push_full(kind, None, message.into(), now_ms, ttl_ms)
    }

    /// Push a toast with a title and an explicit lifetime.
    pub fn push_with_title(
        &mut self,
        kind: AlertKind,
        title: impl Into<String>,
        message: impl Into<String>,
        now_ms: u64,
        ttl_ms: Option<u64>,
    ) -> u64 {
        self.push_full(kind, Some(title.into()), message.into(), now_ms, ttl_ms)
    }

    fn push_full(
        &mut self,
        kind: AlertKind,
        title: Option<String>,
        message: String,
        now_ms: u64,
        ttl_ms: Option<u64>,
    ) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.toasts.push(Toast {
            id,
            kind,
            title,
            message,
            created_at_ms: now_ms,
            ttl_ms,
        });
        while self.toasts.len() > self.capacity {
            self.toasts.remove(0);
        }
        id
    }

    /// Remove the toast with this id. Returns whether it was present.
    pub fn dismiss(&mut self, id: u64) -> bool {
        let before = self.toasts.len();
        self.toasts.retain(|toast| toast.id != id);
        self.toasts.len() != before
    }

    /// Remove every toast expired at `now_ms`; returns the removed ids
    /// in queue order.
    pub fn expire(&mut self, now_ms: u64) -> Vec<u64> {
        let mut removed = Vec::new();
        self.toasts.retain(|toast| {
            if toast.is_expired(now_ms) {
                removed.push(toast.id);
                false
            } else {
                true
            }
        });
        removed
    }

    /// Remove all toasts.
    pub fn clear(&mut self) {
        self.toasts.clear();
    }

    /// The queued toasts, oldest first.
    pub fn toasts(&self) -> &[Toast] {
        &self.toasts
    }

    /// How many toasts are queued.
    pub fn len(&self) -> usize {
        self.toasts.len()
    }

    /// Whether the queue is empty.
    pub fn is_empty(&self) -> bool {
        self.toasts.is_empty()
    }

    /// The toast region element: an `aria-live="polite"` container
    /// with one toast element per queued toast, each dismiss button
    /// carrying `data-dismiss="{id}"`.
    pub fn spec(&self) -> ElementSpec {
        let mut region = ElementSpec::new("div")
            .class("toast-region")
            .attr("aria-live", "polite")
            .attr("aria-atomic", "false");
        for toast in &self.toasts {
            region = region.child(toast.spec());
        }
        region
    }

    /// Render the toast region to an HTML string.
    pub fn to_html(&self) -> String {
        self.spec().to_html()
    }
}
