//! [`Store`]: reducer/dispatch state with selector subscriptions.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::fmt;
use std::rc::{Rc, Weak};

use crate::batch;
use crate::subscription::Subscription;

type Reducer<S, A> = Rc<dyn Fn(&mut S, &A)>;
type Middleware<S, A> = Rc<dyn Fn(&S, &A) -> bool>;
/// Unified subscriber: state snapshot plus the action that caused the
/// change (`None` for [`Store::set_state`]).
type Subscriber<S, A> = Rc<RefCell<dyn FnMut(&S, Option<&A>)>>;

struct Inner<S, A> {
    id: usize,
    state: RefCell<S>,
    reducer: Reducer<S, A>,
    subscribers: RefCell<Vec<(u64, Subscriber<S, A>)>>,
    next_subscriber: Cell<u64>,
    middleware: RefCell<Vec<(u64, Middleware<S, A>)>>,
    next_middleware: Cell<u64>,
    notifying: Cell<bool>,
    /// Notifications queued behind a running notification round.
    queued: RefCell<VecDeque<Option<A>>>,
    /// Coalesced notification owed to the current batch: `Some(action)`
    /// keeps the last dispatched action, outer `None` means nothing owed.
    batch_pending: RefCell<Option<Option<A>>>,
}

/// A reducer store: state changes only through [`Store::dispatch`].
///
/// Clones share the same state. Subscribers can listen to every change,
/// to changes with their action, or to a selected slice of the state
/// ([`Store::select`]), in which case they are only notified when the
/// selected value actually changes. Middleware can veto a dispatch before
/// the reducer runs.
///
/// Dispatches inside [`batch`](crate::batch) update the state immediately
/// but notify once at the end of the batch, with the last action.
///
/// Single-threaded (`Rc`-based) like the rest of this crate; there is no
/// async/thunk support — do async work outside and dispatch the result.
///
/// ```rust
/// use rediv_state::Store;
///
/// #[derive(Clone, PartialEq, Debug)]
/// struct Counter { count: i32, name: String }
/// enum Action { Increment, Rename(String) }
///
/// let store = Store::new(
///     Counter { count: 0, name: "a".into() },
///     |state: &mut Counter, action: &Action| match action {
///         Action::Increment => state.count += 1,
///         Action::Rename(name) => state.name = name.clone(),
///     },
/// );
/// store.dispatch(Action::Increment);
/// assert_eq!(store.get_state().count, 1);
/// ```
pub struct Store<S, A> {
    inner: Rc<Inner<S, A>>,
}

impl<S, A> Clone for Store<S, A> {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
        }
    }
}

impl<S: fmt::Debug + 'static, A: 'static> fmt::Debug for Store<S, A> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Store")
            .field("state", &*self.inner.state.borrow())
            .field("subscribers", &self.subscriber_count())
            .finish()
    }
}

impl<S: 'static, A: 'static> Store<S, A> {
    /// Create a store. The reducer mutates the state in place; it should
    /// be a pure function of `(state, action)` — side effects belong in
    /// subscribers or middleware.
    pub fn new(initial: S, reducer: impl Fn(&mut S, &A) + 'static) -> Self {
        Self {
            inner: Rc::new(Inner {
                id: batch::next_id(),
                state: RefCell::new(initial),
                reducer: Rc::new(reducer),
                subscribers: RefCell::new(Vec::new()),
                next_subscriber: Cell::new(1),
                middleware: RefCell::new(Vec::new()),
                next_middleware: Cell::new(1),
                notifying: Cell::new(false),
                queued: RefCell::new(VecDeque::new()),
                batch_pending: RefCell::new(None),
            }),
        }
    }

    /// Read the state without cloning it.
    pub fn with_state<R>(&self, read: impl FnOnce(&S) -> R) -> R {
        read(&self.inner.state.borrow())
    }

    pub fn subscriber_count(&self) -> usize {
        self.inner.subscribers.borrow().len()
    }

    pub fn middleware_count(&self) -> usize {
        self.inner.middleware.borrow().len()
    }

    /// Add middleware that runs before the reducer, in registration
    /// order. Returning `false` vetoes the dispatch: the reducer does not
    /// run and nobody is notified. Middleware sees the state before the
    /// action and cannot modify the action. The returned handle removes
    /// the middleware when dropped.
    pub fn add_middleware(&self, middleware: impl Fn(&S, &A) -> bool + 'static) -> Subscription {
        let id = self.inner.next_middleware.get();
        self.inner.next_middleware.set(id + 1);
        self.inner
            .middleware
            .borrow_mut()
            .push((id, Rc::new(middleware)));
        let weak: Weak<Inner<S, A>> = Rc::downgrade(&self.inner);
        Subscription::new(move || {
            if let Some(inner) = weak.upgrade() {
                inner
                    .middleware
                    .borrow_mut()
                    .retain(|(existing, _)| *existing != id);
            }
        })
    }

    /// Run `f` as one notification transaction. See [`batch`](crate::batch).
    pub fn batch<R>(&self, f: impl FnOnce() -> R) -> R {
        batch::batch(f)
    }

    /// Alias for [`Store::batch`].
    pub fn transaction<R>(&self, f: impl FnOnce() -> R) -> R {
        batch::batch(f)
    }

    fn subscribe_raw(&self, subscriber: Subscriber<S, A>) -> Subscription {
        let id = self.inner.next_subscriber.get();
        self.inner.next_subscriber.set(id + 1);
        self.inner.subscribers.borrow_mut().push((id, subscriber));
        let weak: Weak<Inner<S, A>> = Rc::downgrade(&self.inner);
        Subscription::new(move || {
            if let Some(inner) = weak.upgrade() {
                inner
                    .subscribers
                    .borrow_mut()
                    .retain(|(existing, _)| *existing != id);
            }
        })
    }

    /// Subscribe to every state change.
    pub fn subscribe(&self, mut subscriber: impl FnMut(&S) + 'static) -> Subscription {
        self.subscribe_raw(Rc::new(RefCell::new(
            move |state: &S, _action: Option<&A>| subscriber(state),
        )))
    }

    /// Subscribe to dispatches, receiving the action as well.
    /// [`Store::set_state`] does not call these subscribers (it has no
    /// action); plain and selector subscribers still fire.
    pub fn subscribe_with_action(
        &self,
        mut subscriber: impl FnMut(&S, &A) + 'static,
    ) -> Subscription {
        self.subscribe_raw(Rc::new(RefCell::new(
            move |state: &S, action: Option<&A>| {
                if let Some(action) = action {
                    subscriber(state, action);
                }
            },
        )))
    }

    /// Subscribe to a selected slice of the state. The subscriber is only
    /// called when the selected value changes ([`PartialEq`]).
    pub fn select<T, Sel, Callback>(&self, selector: Sel, mut callback: Callback) -> Subscription
    where
        T: Clone + PartialEq + 'static,
        Sel: Fn(&S) -> T + 'static,
        Callback: FnMut(&T) + 'static,
    {
        let last = Rc::new(RefCell::new(selector(&self.inner.state.borrow())));
        self.subscribe_raw(Rc::new(RefCell::new(
            move |state: &S, _action: Option<&A>| {
                let selected = selector(state);
                if *last.borrow() != selected {
                    *last.borrow_mut() = selected.clone();
                    callback(&selected);
                }
            },
        )))
    }

    /// Like [`Store::select`], but also calls the callback once,
    /// immediately, with the currently selected value.
    pub fn select_immediate<T, Sel, Callback>(
        &self,
        selector: Sel,
        mut callback: Callback,
    ) -> Subscription
    where
        T: Clone + PartialEq + 'static,
        Sel: Fn(&S) -> T + 'static,
        Callback: FnMut(&T) + 'static,
    {
        let current = selector(&self.inner.state.borrow());
        callback(&current);
        self.select(selector, callback)
    }
}

impl<S: Clone + 'static, A: 'static> Store<S, A> {
    /// Clone the current state out.
    pub fn get_state(&self) -> S {
        self.inner.state.borrow().clone()
    }

    /// Run middleware, then the reducer, then notify subscribers.
    /// Returns `false` if middleware vetoed the dispatch.
    pub fn dispatch(&self, action: A) -> bool {
        if !self.middleware_allows(&action) {
            return false;
        }
        (self.inner.reducer)(&mut self.inner.state.borrow_mut(), &action);
        self.changed(Some(action));
        true
    }

    /// Replace the whole state outside the reducer (e.g. after loading
    /// persisted state) and notify plain and selector subscribers.
    pub fn set_state(&self, state: S) {
        *self.inner.state.borrow_mut() = state;
        self.changed(None);
    }

    fn middleware_allows(&self, action: &A) -> bool {
        let middleware: Vec<Middleware<S, A>> = self
            .inner
            .middleware
            .borrow()
            .iter()
            .map(|(_, middleware)| middleware.clone())
            .collect();
        let state = self.inner.state.borrow();
        middleware
            .iter()
            .all(|middleware| middleware(&state, action))
    }

    fn changed(&self, action: Option<A>) {
        changed(&self.inner, action);
    }
}

impl<S: Clone + PartialEq + 'static, A: 'static> Store<S, A> {
    /// Like [`Store::dispatch`], but if the reducer leaves the state
    /// equal to before, subscribers are not notified. Returns whether
    /// the state changed (also `false` when middleware vetoes).
    pub fn dispatch_if_changed(&self, action: A) -> bool {
        if !self.middleware_allows(&action) {
            return false;
        }
        let before = self.get_state();
        (self.inner.reducer)(&mut self.inner.state.borrow_mut(), &action);
        if *self.inner.state.borrow() == before {
            return false;
        }
        self.changed(Some(action));
        true
    }

    /// Like [`Store::set_state`], but only if the new state differs.
    /// Returns whether the state changed.
    pub fn set_state_if_changed(&self, state: S) -> bool {
        if *self.inner.state.borrow() == state {
            return false;
        }
        self.set_state(state);
        true
    }
}

fn changed<S: Clone + 'static, A: 'static>(inner: &Rc<Inner<S, A>>, action: Option<A>) {
    if batch::is_batching() {
        let first_pending = inner.batch_pending.borrow().is_none();
        *inner.batch_pending.borrow_mut() = Some(action);
        if first_pending {
            let weak = Rc::downgrade(inner);
            batch::defer(
                inner.id,
                Rc::new(move || {
                    if let Some(inner) = weak.upgrade() {
                        let action = inner.batch_pending.borrow_mut().take();
                        if let Some(action) = action {
                            notify_now(&inner, action);
                        }
                    }
                }),
            );
        }
        return;
    }
    notify_now(inner, action);
}

fn notify_now<S: Clone + 'static, A: 'static>(inner: &Rc<Inner<S, A>>, action: Option<A>) {
    if inner.notifying.get() {
        inner.queued.borrow_mut().push_back(action);
        return;
    }
    let _guard = NotifyGuard::new(inner);
    let mut action = action;
    loop {
        // Snapshot state and subscribers so callbacks may dispatch,
        // subscribe and unsubscribe without borrow panics. A dispatch
        // from inside a callback queues one more round (see above).
        let state = inner.state.borrow().clone();
        let subscribers: Vec<(u64, Subscriber<S, A>)> = inner.subscribers.borrow().clone();
        for (id, subscriber) in subscribers {
            let still_subscribed = inner
                .subscribers
                .borrow()
                .iter()
                .any(|(existing, _)| *existing == id);
            if still_subscribed {
                subscriber.borrow_mut()(&state, action.as_ref());
            }
        }
        match inner.queued.borrow_mut().pop_front() {
            Some(next) => action = next,
            None => return,
        }
    }
}

/// Resets the `notifying` flag even if a subscriber panics.
struct NotifyGuard<'a, S, A>(&'a Rc<Inner<S, A>>);

impl<'a, S, A> NotifyGuard<'a, S, A> {
    fn new(inner: &'a Rc<Inner<S, A>>) -> Self {
        inner.notifying.set(true);
        Self(inner)
    }
}

impl<S, A> Drop for NotifyGuard<'_, S, A> {
    fn drop(&mut self) {
        self.0.notifying.set(false);
    }
}
