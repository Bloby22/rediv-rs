//! Unsubscribe handles returned by every `subscribe` call in this crate.

use std::fmt;

/// Handle for one registered subscriber (or middleware).
///
/// Dropping the handle unsubscribes. Keep it alive for as long as the
/// subscription should stay active, call [`Subscription::unsubscribe`] to
/// end it explicitly, or [`Subscription::detach`] to let it live for the
/// rest of the program without keeping the handle.
#[must_use = "dropping a Subscription unsubscribes; keep it or call detach()"]
pub struct Subscription {
    on_unsubscribe: Option<Box<dyn FnOnce()>>,
}

impl Subscription {
    pub(crate) fn new(on_unsubscribe: impl FnOnce() + 'static) -> Self {
        Self {
            on_unsubscribe: Some(Box::new(on_unsubscribe)),
        }
    }

    /// Unsubscribe now. Equivalent to dropping the handle.
    pub fn unsubscribe(mut self) {
        if let Some(on_unsubscribe) = self.on_unsubscribe.take() {
            on_unsubscribe();
        }
    }

    /// Keep the subscription active forever, discarding the handle.
    ///
    /// There is no way to unsubscribe after detaching, so prefer keeping
    /// the handle unless the subscription really is program-lifetime.
    pub fn detach(mut self) {
        self.on_unsubscribe = None;
    }

    /// Whether this handle still controls a live subscription.
    pub fn is_active(&self) -> bool {
        self.on_unsubscribe.is_some()
    }
}

impl Drop for Subscription {
    fn drop(&mut self) {
        if let Some(on_unsubscribe) = self.on_unsubscribe.take() {
            on_unsubscribe();
        }
    }
}

impl fmt::Debug for Subscription {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Subscription")
            .field("active", &self.is_active())
            .finish()
    }
}
