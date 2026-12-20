//! [`Atom`]: a cloneable handle to one reactive value.

use std::cell::{Cell, RefCell};
use std::fmt;
use std::rc::{Rc, Weak};

use crate::batch;
use crate::derived::Derived;
use crate::subscription::Subscription;

type Subscriber<T> = Rc<RefCell<dyn FnMut(&T)>>;

struct Inner<T> {
    id: usize,
    value: RefCell<T>,
    subscribers: RefCell<Vec<(u64, Subscriber<T>)>>,
    next_subscriber: Cell<u64>,
    /// A notification is owed (deferred by a batch, or queued behind a
    /// notification round that is currently running).
    pending: Cell<bool>,
    notifying: Cell<bool>,
}

/// A cloneable handle to a single reactive value.
///
/// Clones share the same value and the same subscribers. Writing through
/// one clone notifies subscribers registered through any clone.
///
/// Values are expected to be [`Clone`]: each notification round hands
/// subscribers a snapshot, so a subscriber may safely read or even write
/// the atom from inside its callback. For large values, store an `Rc`
/// inside the atom.
///
/// Atoms are single-threaded (`Rc`-based, like the Rediv runtime itself):
/// they are neither `Send` nor `Sync`.
///
/// ```rust
/// use rediv_state::Atom;
/// use std::cell::RefCell;
/// use std::rc::Rc;
///
/// let count = Atom::new(0);
/// let seen = Rc::new(RefCell::new(Vec::new()));
/// let seen_in_sub = seen.clone();
/// let _sub = count.subscribe(move |value| seen_in_sub.borrow_mut().push(*value));
///
/// count.set(1);
/// count.update(|value| *value += 1);
/// assert_eq!(count.get(), 2);
/// assert_eq!(*seen.borrow(), vec![1, 2]);
/// ```
pub struct Atom<T> {
    inner: Rc<Inner<T>>,
}

impl<T> Clone for Atom<T> {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
        }
    }
}

impl<T: fmt::Debug + 'static> fmt::Debug for Atom<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Atom")
            .field("value", &*self.inner.value.borrow())
            .field("subscribers", &self.subscriber_count())
            .finish()
    }
}

impl<T: 'static> Atom<T> {
    pub fn new(value: T) -> Self {
        Self {
            inner: Rc::new(Inner {
                id: batch::next_id(),
                value: RefCell::new(value),
                subscribers: RefCell::new(Vec::new()),
                next_subscriber: Cell::new(1),
                pending: Cell::new(false),
                notifying: Cell::new(false),
            }),
        }
    }

    /// Read the current value without cloning it.
    pub fn with<R>(&self, read: impl FnOnce(&T) -> R) -> R {
        read(&self.inner.value.borrow())
    }

    /// Whether two handles point at the same atom.
    pub fn same_atom(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.inner, &other.inner)
    }

    pub fn subscriber_count(&self) -> usize {
        self.inner.subscribers.borrow().len()
    }

    /// Register `subscriber` to be called with the new value on every
    /// change. The returned handle unsubscribes when dropped.
    ///
    /// The subscriber is not called with the current value; see
    /// [`Atom::subscribe_immediate`] for that.
    pub fn subscribe(&self, subscriber: impl FnMut(&T) + 'static) -> Subscription {
        let id = self.inner.next_subscriber.get();
        self.inner.next_subscriber.set(id + 1);
        self.inner
            .subscribers
            .borrow_mut()
            .push((id, Rc::new(RefCell::new(subscriber))));
        let weak: Weak<Inner<T>> = Rc::downgrade(&self.inner);
        Subscription::new(move || {
            if let Some(inner) = weak.upgrade() {
                inner
                    .subscribers
                    .borrow_mut()
                    .retain(|(existing, _)| *existing != id);
            }
        })
    }

    /// Like [`Atom::subscribe`], but also calls the subscriber once,
    /// immediately, with the current value.
    pub fn subscribe_immediate(&self, subscriber: impl FnMut(&T) + 'static) -> Subscription
    where
        T: Clone,
    {
        let subscriber: Subscriber<T> = Rc::new(RefCell::new(subscriber));
        let in_subscription = subscriber.clone();
        let subscription = self.subscribe(move |value| in_subscription.borrow_mut()(value));
        // Immediate call with a snapshot, so the callback may write the
        // atom (which then notifies this subscriber again, as usual).
        let current = self.get();
        subscriber.borrow_mut()(&current);
        subscription
    }

    /// Run `f` as one notification transaction for this atom (and, because
    /// batching is thread-local, for every other atom/store touched inside
    /// `f`). Subscribers are notified once, with the final value.
    /// See [`batch`](crate::batch).
    pub fn batch<R>(&self, f: impl FnOnce() -> R) -> R {
        batch::batch(f)
    }

    /// Alias for [`Atom::batch`].
    pub fn transaction<R>(&self, f: impl FnOnce() -> R) -> R {
        batch::batch(f)
    }
}

impl<T: Clone + 'static> Atom<T> {
    /// Clone the current value out.
    pub fn get(&self) -> T {
        self.inner.value.borrow().clone()
    }

    /// Replace the value and notify subscribers, even if the new value
    /// equals the old one. Use [`Atom::set_if_changed`] to suppress
    /// notifications for equal values.
    pub fn set(&self, value: T) {
        *self.inner.value.borrow_mut() = value;
        self.changed();
    }

    /// Replace the value, returning the old one, and notify subscribers.
    pub fn replace(&self, value: T) -> T {
        let old = std::mem::replace(&mut *self.inner.value.borrow_mut(), value);
        self.changed();
        old
    }

    /// Mutate the value in place and notify subscribers.
    pub fn update(&self, update: impl FnOnce(&mut T)) {
        update(&mut self.inner.value.borrow_mut());
        self.changed();
    }

    /// Notify subscribers with the current value without changing it.
    /// Useful after mutating through interior mutability inside `T`.
    pub fn notify(&self) {
        self.changed();
    }

    fn changed(&self) {
        changed(&self.inner);
    }
}

impl<T: Clone + PartialEq + 'static> Atom<T> {
    /// Replace the value and notify subscribers, but only if the new value
    /// differs from the current one. Returns whether the value changed.
    pub fn set_if_changed(&self, value: T) -> bool {
        if *self.inner.value.borrow() == value {
            return false;
        }
        *self.inner.value.borrow_mut() = value;
        self.changed();
        true
    }

    /// Mutate a copy of the value and commit it only if it differs from
    /// the current value. Returns whether the value changed.
    pub fn update_if_changed(&self, update: impl FnOnce(&mut T)) -> bool {
        let mut next = self.get();
        update(&mut next);
        self.set_if_changed(next)
    }

    /// Derive a value from this atom. See [`Derived::map`].
    pub fn map<U: Clone + PartialEq + 'static>(
        &self,
        map: impl Fn(&T) -> U + 'static,
    ) -> Derived<U> {
        Derived::map(self, map)
    }

    /// Derive a value from this atom and another one.
    /// See [`Derived::combine`].
    pub fn combine<U: Clone + PartialEq + 'static, V: Clone + PartialEq + 'static>(
        &self,
        other: &Atom<U>,
        combine: impl Fn(&T, &U) -> V + 'static,
    ) -> Derived<V> {
        Derived::combine(self, other, combine)
    }
}

fn changed<T: Clone + 'static>(inner: &Rc<Inner<T>>) {
    if batch::is_batching() {
        if !inner.pending.replace(true) {
            let weak = Rc::downgrade(inner);
            batch::defer(
                inner.id,
                Rc::new(move || {
                    if let Some(inner) = weak.upgrade() {
                        notify_now(&inner);
                    }
                }),
            );
        }
        return;
    }
    notify_now(inner);
}

fn notify_now<T: Clone + 'static>(inner: &Rc<Inner<T>>) {
    if inner.notifying.get() {
        // A subscriber wrote the atom during a notification round; queue
        // one more round with the latest value instead of recursing.
        inner.pending.set(true);
        return;
    }
    let _guard = NotifyGuard::new(inner);
    loop {
        inner.pending.set(false);
        // Snapshot the value and the subscriber list so callbacks may
        // read, write, subscribe and unsubscribe without borrow panics.
        let value = inner.value.borrow().clone();
        let subscribers: Vec<(u64, Subscriber<T>)> = inner.subscribers.borrow().clone();
        for (id, subscriber) in subscribers {
            // Skip subscribers removed earlier in this round.
            let still_subscribed = inner
                .subscribers
                .borrow()
                .iter()
                .any(|(existing, _)| *existing == id);
            if still_subscribed {
                subscriber.borrow_mut()(&value);
            }
        }
        if !inner.pending.get() {
            return;
        }
        if batch::is_batching() {
            // The write happened inside a batch started by a subscriber;
            // the batch flush will deliver the owed notification.
            let weak = Rc::downgrade(inner);
            batch::defer(
                inner.id,
                Rc::new(move || {
                    if let Some(inner) = weak.upgrade() {
                        notify_now(&inner);
                    }
                }),
            );
            return;
        }
    }
}

/// Resets the `notifying` flag even if a subscriber panics, so the atom
/// stays usable after the panic is caught.
struct NotifyGuard<'a, T>(&'a Rc<Inner<T>>);

impl<'a, T> NotifyGuard<'a, T> {
    fn new(inner: &'a Rc<Inner<T>>) -> Self {
        inner.notifying.set(true);
        Self(inner)
    }
}

impl<T> Drop for NotifyGuard<'_, T> {
    fn drop(&mut self) {
        self.0.notifying.set(false);
    }
}
