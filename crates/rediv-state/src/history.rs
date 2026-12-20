//! [`History`]: undo/redo wrapper around an atom value.

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

use crate::atom::Atom;
use crate::subscription::Subscription;

/// Default maximum number of past entries kept by [`History::new`].
pub const DEFAULT_HISTORY_LIMIT: usize = 100;

struct Stacks<T> {
    past: Vec<T>,
    future: Vec<T>,
}

/// Undo/redo history for one value.
///
/// [`History::set`] records the previous value on the past stack and
/// clears the future stack. [`History::undo`] / [`History::redo`] move
/// through the stacks. Every present-value change notifies subscribers,
/// exactly like an [`Atom`] — subscribe with [`History::subscribe`].
///
/// Clones share the same history. The past stack is capped (`limit`
/// entries, oldest dropped first); the future stack is bounded by how
/// much was undone.
///
/// ```rust
/// use rediv_state::History;
///
/// let history = History::new("a".to_string());
/// history.set("b".to_string());
/// history.set("c".to_string());
/// assert!(history.undo());
/// assert_eq!(history.present(), "b");
/// assert!(history.redo());
/// assert_eq!(history.present(), "c");
/// ```
pub struct History<T> {
    present: Atom<T>,
    stacks: Rc<RefCell<Stacks<T>>>,
    limit: Rc<RefCell<usize>>,
}

impl<T> Clone for History<T> {
    fn clone(&self) -> Self {
        Self {
            present: self.present.clone(),
            stacks: self.stacks.clone(),
            limit: self.limit.clone(),
        }
    }
}

impl<T: fmt::Debug + Clone + 'static> fmt::Debug for History<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("History")
            .field("present", &self.present.get())
            .field("past_len", &self.past_len())
            .field("future_len", &self.future_len())
            .field("limit", &self.limit())
            .finish()
    }
}

impl<T: 'static> History<T> {
    /// History with the [`DEFAULT_HISTORY_LIMIT`].
    pub fn new(initial: T) -> Self {
        Self::with_limit(initial, DEFAULT_HISTORY_LIMIT)
    }

    /// History keeping at most `limit` past entries. A limit of 0 keeps
    /// no past at all (undo never available).
    pub fn with_limit(initial: T, limit: usize) -> Self {
        Self {
            present: Atom::new(initial),
            stacks: Rc::new(RefCell::new(Stacks {
                past: Vec::new(),
                future: Vec::new(),
            })),
            limit: Rc::new(RefCell::new(limit)),
        }
    }

    pub fn limit(&self) -> usize {
        *self.limit.borrow()
    }

    /// Change the past-stack cap, trimming the oldest entries if needed.
    pub fn set_limit(&self, limit: usize) {
        *self.limit.borrow_mut() = limit;
        self.trim_past();
    }

    pub fn past_len(&self) -> usize {
        self.stacks.borrow().past.len()
    }

    pub fn future_len(&self) -> usize {
        self.stacks.borrow().future.len()
    }

    pub fn can_undo(&self) -> bool {
        !self.stacks.borrow().past.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.stacks.borrow().future.is_empty()
    }

    /// Forget past and future, keeping the present value.
    pub fn clear(&self) {
        let mut stacks = self.stacks.borrow_mut();
        stacks.past.clear();
        stacks.future.clear();
    }

    /// Subscribe to present-value changes (set, undo and redo alike).
    pub fn subscribe(&self, subscriber: impl FnMut(&T) + 'static) -> Subscription {
        self.present.subscribe(subscriber)
    }

    fn trim_past(&self) {
        let limit = self.limit();
        let mut stacks = self.stacks.borrow_mut();
        if stacks.past.len() > limit {
            let excess = stacks.past.len() - limit;
            stacks.past.drain(..excess);
        }
    }
}

impl<T: Clone + 'static> History<T> {
    /// The current value.
    pub fn present(&self) -> T {
        self.present.get()
    }

    /// Alias for [`History::present`].
    pub fn get(&self) -> T {
        self.present.get()
    }

    /// Past values, oldest first.
    pub fn past(&self) -> Vec<T> {
        self.stacks.borrow().past.clone()
    }

    /// Undone values available for redo; the last element is what the
    /// next [`History::redo`] restores.
    pub fn future(&self) -> Vec<T> {
        self.stacks.borrow().future.clone()
    }

    /// Set a new present value, recording the old one for undo and
    /// clearing the redo stack. Notifies subscribers.
    pub fn set(&self, value: T) {
        let old = self.present.get();
        {
            let mut stacks = self.stacks.borrow_mut();
            stacks.past.push(old);
            stacks.future.clear();
        }
        self.trim_past();
        self.present.set(value);
    }

    /// Mutate the present value, recording the old one for undo.
    pub fn update(&self, update: impl FnOnce(&mut T)) {
        let mut next = self.present.get();
        update(&mut next);
        self.set(next);
    }

    /// Step back one entry. Returns `false` when there is nothing to undo.
    pub fn undo(&self) -> bool {
        let previous = {
            let mut stacks = self.stacks.borrow_mut();
            match stacks.past.pop() {
                Some(previous) => {
                    let current = self.present.get();
                    stacks.future.push(current);
                    previous
                }
                None => return false,
            }
        };
        self.present.set(previous);
        true
    }

    /// Step forward one entry. Returns `false` when there is nothing to
    /// redo.
    pub fn redo(&self) -> bool {
        let next = {
            let mut stacks = self.stacks.borrow_mut();
            match stacks.future.pop() {
                Some(next) => {
                    let current = self.present.get();
                    stacks.past.push(current);
                    next
                }
                None => return false,
            }
        };
        self.trim_past();
        self.present.set(next);
        true
    }
}

impl<T: Clone + PartialEq + 'static> History<T> {
    /// Like [`History::set`], but a value equal to the present one is
    /// ignored (no history entry, no notification). Returns whether the
    /// value changed.
    pub fn set_if_changed(&self, value: T) -> bool {
        if self.present.with(|present| *present == value) {
            return false;
        }
        self.set(value);
        true
    }

    /// Like [`History::update`], but ignored if the result equals the
    /// present value. Returns whether the value changed.
    pub fn update_if_changed(&self, update: impl FnOnce(&mut T)) -> bool {
        let mut next = self.present.get();
        update(&mut next);
        self.set_if_changed(next)
    }
}
