//! Shared reactive value handles.

use std::cell::RefCell;
use std::rc::Rc;

use super::subscribers::Subscribers;

/// A shared value. A component that reads it while rendering is re-rendered
/// when it changes.
///
/// Create it once, outside the component or in a hook: a `Signal::new` in the
/// render body starts over on every render.
pub struct Signal<T>(Rc<Inner<T>>);

struct Inner<T> {
    value: RefCell<T>,
    subscribers: Subscribers,
}

impl<T> Clone for Signal<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T> Signal<T> {
    pub fn new(value: T) -> Self {
        Self(Rc::new(Inner {
            value: RefCell::new(value),
            subscribers: Subscribers::default(),
        }))
    }

    pub fn get(&self) -> T
    where
        T: Clone,
    {
        self.0.subscribers.track();
        self.0.value.borrow().clone()
    }

    pub fn set(&self, value: T) {
        *self.0.value.borrow_mut() = value;
        self.0.subscribers.notify();
    }

    pub fn update(&self, update: impl FnOnce(&mut T)) {
        update(&mut self.0.value.borrow_mut());
        self.0.subscribers.notify();
    }
}
