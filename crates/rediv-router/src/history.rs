//! [`MemoryHistory`]: an in-memory history stack with listeners.
//!
//! This is the testable, target-independent counterpart of the
//! browser history: the same push / replace / back / forward shape,
//! usable in native tests, in a desktop shell, or as the state behind
//! a custom navigation UI. Clones share one stack.

use std::cell::RefCell;
use std::rc::Rc;

use crate::url::Location;

/// How a history change happened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HistoryAction {
    /// A new entry was pushed.
    Push,
    /// The current entry was replaced.
    Replace,
    /// The position moved within existing entries (back, forward, go).
    Pop,
}

/// A history change, delivered to listeners after the change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryEvent {
    /// How the change happened.
    pub action: HistoryAction,
    /// The new current location.
    pub location: Location,
}

type Listener = Rc<dyn Fn(&HistoryEvent)>;

struct Inner {
    entries: Vec<Location>,
    index: usize,
    listeners: Vec<(u64, Listener)>,
    next_listener_id: u64,
}

/// An in-memory history stack. Never empty: there is always a current
/// entry.
///
/// Listeners are called synchronously after each change, in
/// registration order, with the borrow on the stack released — a
/// listener may read the history, and even navigate, though navigating
/// from a listener recurses into the listeners again.
#[derive(Clone)]
pub struct MemoryHistory {
    inner: Rc<RefCell<Inner>>,
}

impl Default for MemoryHistory {
    fn default() -> Self {
        MemoryHistory::new()
    }
}

impl MemoryHistory {
    /// A history with a single root entry (`/`).
    pub fn new() -> MemoryHistory {
        MemoryHistory::with_initial("/")
    }

    /// A history starting at `initial`.
    pub fn with_initial(initial: impl Into<Location>) -> MemoryHistory {
        MemoryHistory {
            inner: Rc::new(RefCell::new(Inner {
                entries: vec![initial.into()],
                index: 0,
                listeners: Vec::new(),
                next_listener_id: 1,
            })),
        }
    }

    /// A history from existing entries and a position in them.
    /// Returns `None` if `entries` is empty or `index` is out of
    /// range.
    pub fn from_entries(
        entries: impl IntoIterator<Item = impl Into<Location>>,
        index: usize,
    ) -> Option<MemoryHistory> {
        let entries: Vec<Location> = entries.into_iter().map(Into::into).collect();
        if entries.is_empty() || index >= entries.len() {
            return None;
        }
        Some(MemoryHistory {
            inner: Rc::new(RefCell::new(Inner {
                entries,
                index,
                listeners: Vec::new(),
                next_listener_id: 1,
            })),
        })
    }

    /// The current location.
    pub fn current(&self) -> Location {
        let inner = self.inner.borrow();
        inner.entries[inner.index].clone()
    }

    /// The current path, without query or fragment.
    pub fn current_path(&self) -> String {
        self.current().path
    }

    /// All entries, oldest first.
    pub fn entries(&self) -> Vec<Location> {
        self.inner.borrow().entries.clone()
    }

    /// The position of the current entry.
    pub fn index(&self) -> usize {
        self.inner.borrow().index
    }

    /// Number of entries.
    pub fn len(&self) -> usize {
        self.inner.borrow().entries.len()
    }

    /// Always `false` — a history always has a current entry — but
    /// present so `len` has its usual partner.
    pub fn is_empty(&self) -> bool {
        false
    }

    /// Whether [`MemoryHistory::back`] would move.
    pub fn can_go_back(&self) -> bool {
        self.inner.borrow().index > 0
    }

    /// Whether [`MemoryHistory::forward`] would move.
    pub fn can_go_forward(&self) -> bool {
        let inner = self.inner.borrow();
        inner.index + 1 < inner.entries.len()
    }

    /// Push a new entry, discarding any forward entries. Pushing the
    /// same location again still adds an entry, like the browser.
    pub fn push(&self, location: impl Into<Location>) {
        let location = location.into();
        let listeners = {
            let mut inner = self.inner.borrow_mut();
            let keep = inner.index + 1;
            inner.entries.truncate(keep);
            inner.entries.push(location.clone());
            inner.index += 1;
            inner.listeners.clone()
        };
        notify(
            &listeners,
            &HistoryEvent {
                action: HistoryAction::Push,
                location,
            },
        );
    }

    /// Replace the current entry, keeping forward entries.
    pub fn replace(&self, location: impl Into<Location>) {
        let location = location.into();
        let listeners = {
            let mut inner = self.inner.borrow_mut();
            let index = inner.index;
            inner.entries[index] = location.clone();
            inner.listeners.clone()
        };
        notify(
            &listeners,
            &HistoryEvent {
                action: HistoryAction::Replace,
                location,
            },
        );
    }

    /// Move one entry back. Returns whether it moved; at the oldest
    /// entry nothing happens and no listener fires.
    pub fn back(&self) -> bool {
        self.go(-1)
    }

    /// Move one entry forward. Returns whether it moved.
    pub fn forward(&self) -> bool {
        self.go(1)
    }

    /// Move by `delta` entries (negative is back). The move is
    /// all-or-nothing: if the target position is out of range,
    /// nothing happens and this returns `false`. `go(0)` never moves.
    pub fn go(&self, delta: isize) -> bool {
        if delta == 0 {
            return false;
        }
        let (location, listeners) = {
            let mut inner = self.inner.borrow_mut();
            let target = inner.index as isize + delta;
            if target < 0 || target as usize >= inner.entries.len() {
                return false;
            }
            inner.index = target as usize;
            (inner.entries[inner.index].clone(), inner.listeners.clone())
        };
        notify(
            &listeners,
            &HistoryEvent {
                action: HistoryAction::Pop,
                location,
            },
        );
        true
    }

    /// Listen for history changes. The returned [`Subscription`]
    /// unregisters the listener when dropped or when
    /// [`Subscription::unsubscribe`] is called; keep it alive for as
    /// long as the listener should run.
    pub fn listen<F>(&self, listener: F) -> Subscription
    where
        F: Fn(&HistoryEvent) + 'static,
    {
        let id = {
            let mut inner = self.inner.borrow_mut();
            let id = inner.next_listener_id;
            inner.next_listener_id += 1;
            inner.listeners.push((id, Rc::new(listener)));
            id
        };
        Subscription {
            inner: Rc::downgrade(&self.inner),
            id,
            active: true,
        }
    }

    /// How many listeners are registered.
    pub fn listener_count(&self) -> usize {
        self.inner.borrow().listeners.len()
    }
}

fn notify(listeners: &[(u64, Listener)], event: &HistoryEvent) {
    for (_, listener) in listeners {
        listener(event);
    }
}

/// Handle for a [`MemoryHistory`] listener. Dropping it unregisters
/// the listener.
pub struct Subscription {
    inner: std::rc::Weak<RefCell<Inner>>,
    id: u64,
    active: bool,
}

impl Subscription {
    /// Unregister the listener now.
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
        if let Some(inner) = self.inner.upgrade() {
            // A listener unsubscribing itself mid-notification would
            // find the stack already borrowed only if notification
            // held the borrow, which it does not.
            if let Ok(mut inner) = inner.try_borrow_mut() {
                inner.listeners.retain(|(id, _)| *id != self.id);
            }
        }
    }
}

impl Drop for Subscription {
    fn drop(&mut self) {
        self.remove();
    }
}
