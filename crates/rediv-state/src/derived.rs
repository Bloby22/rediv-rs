//! [`Derived`]: a read-only value computed from one or two source atoms.

use std::any::Any;
use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

use crate::atom::Atom;
use crate::subscription::Subscription;

struct Inner<T> {
    atom: Atom<T>,
    /// Subscriptions to the source atoms; dropping them would freeze the
    /// derived value, so they live as long as any clone of the `Derived`.
    _source_subscriptions: Vec<Subscription>,
    /// Keeps source atoms / intermediate derived values alive.
    _keep_alive: Vec<Box<dyn Any>>,
}

/// A read-only value computed from source atom(s).
///
/// Recomputation is eager but guarded twice: the compute function only
/// runs when a source value actually changed (compared with [`PartialEq`],
/// so a source `set` with an equal value costs nothing), and subscribers
/// are only notified when the computed result changed.
///
/// Clones share the same derived value. The derived value keeps its
/// sources alive; dropping every clone unsubscribes from the sources.
///
/// ```rust
/// use rediv_state::{Atom, Derived};
///
/// let count = Atom::new(2);
/// let doubled = Derived::map(&count, |value| value * 2);
/// assert_eq!(doubled.get(), 4);
/// count.set(3);
/// assert_eq!(doubled.get(), 6);
/// ```
pub struct Derived<T> {
    inner: Rc<Inner<T>>,
}

impl<T> Clone for Derived<T> {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
        }
    }
}

impl<T: fmt::Debug + Clone + 'static> fmt::Debug for Derived<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Derived")
            .field("value", &self.inner.atom.get())
            .field("subscribers", &self.inner.atom.subscriber_count())
            .finish()
    }
}

impl<T: Clone + PartialEq + 'static> Derived<T> {
    /// Derive a value from one atom.
    pub fn map<A: Clone + PartialEq + 'static>(
        source: &Atom<A>,
        map: impl Fn(&A) -> T + 'static,
    ) -> Self {
        let atom = Atom::new(map(&source.get()));
        let last_source = Rc::new(RefCell::new(source.get()));
        let target = atom.clone();
        let subscription = source.subscribe(move |value| {
            if *last_source.borrow() == *value {
                return;
            }
            *last_source.borrow_mut() = value.clone();
            target.set_if_changed(map(value));
        });
        Self {
            inner: Rc::new(Inner {
                atom,
                _source_subscriptions: vec![subscription],
                _keep_alive: vec![Box::new(source.clone())],
            }),
        }
    }

    /// Derive a value from two atoms.
    ///
    /// If both sources change, wrap the writes in [`batch`](crate::batch)
    /// so this recomputes once with both new values instead of once per
    /// source.
    pub fn combine<A: Clone + PartialEq + 'static, B: Clone + PartialEq + 'static>(
        first: &Atom<A>,
        second: &Atom<B>,
        combine: impl Fn(&A, &B) -> T + 'static,
    ) -> Self {
        let combine = Rc::new(combine);
        let atom = Atom::new(combine(&first.get(), &second.get()));
        let last_pair = Rc::new(RefCell::new((first.get(), second.get())));

        let recompute = {
            let first = first.clone();
            let second = second.clone();
            let last_pair = last_pair.clone();
            let target = atom.clone();
            let combine = combine.clone();
            move || {
                let pair = (first.get(), second.get());
                if *last_pair.borrow() == pair {
                    return;
                }
                let next = combine(&pair.0, &pair.1);
                *last_pair.borrow_mut() = pair;
                target.set_if_changed(next);
            }
        };
        let recompute_first = recompute.clone();
        let first_subscription = first.subscribe(move |_| recompute_first());
        let second_subscription = second.subscribe(move |_| recompute());

        Self {
            inner: Rc::new(Inner {
                atom,
                _source_subscriptions: vec![first_subscription, second_subscription],
                _keep_alive: vec![Box::new(first.clone()), Box::new(second.clone())],
            }),
        }
    }

    /// Derive a further value from this one. The intermediate stays alive
    /// as long as the new derived value does. (Named `map_to` because
    /// `Derived::map` is the constructor from an atom.)
    pub fn map_to<U: Clone + PartialEq + 'static>(
        &self,
        map: impl Fn(&T) -> U + 'static,
    ) -> Derived<U> {
        let mut derived = Derived::map(&self.inner.atom, map);
        // Derived::map kept the intermediate atom alive; also keep this
        // Derived alive, because dropping it would unsubscribe the
        // intermediate atom from its own sources and freeze it.
        let inner =
            Rc::get_mut(&mut derived.inner).expect("freshly created Derived has a single owner");
        inner._keep_alive.push(Box::new(self.clone()));
        derived
    }

    pub fn get(&self) -> T {
        self.inner.atom.get()
    }

    /// Read the current value without cloning it.
    pub fn with<R>(&self, read: impl FnOnce(&T) -> R) -> R {
        self.inner.atom.with(read)
    }

    pub fn subscribe(&self, subscriber: impl FnMut(&T) + 'static) -> Subscription {
        self.inner.atom.subscribe(subscriber)
    }

    /// Like [`Derived::subscribe`], but also calls the subscriber once,
    /// immediately, with the current value.
    pub fn subscribe_immediate(&self, subscriber: impl FnMut(&T) + 'static) -> Subscription {
        self.inner.atom.subscribe_immediate(subscriber)
    }

    pub fn subscriber_count(&self) -> usize {
        self.inner.atom.subscriber_count()
    }
}
