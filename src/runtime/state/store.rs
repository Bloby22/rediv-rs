//! Cloneable shared state container.

use std::cell::RefCell;
use std::rc::Rc;

use super::subscribers::Subscribers;

/// Like [`Signal`](super::Signal), for values that are read and changed in
/// place rather than cloned.
pub struct Store<T>(Rc<Inner<T>>);

struct Inner<T> {
    value: RefCell<T>,
    subscribers: Subscribers,
}

impl<T> Clone for Store<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T> Store<T> {
    pub fn new(value: T) -> Self {
        Self(Rc::new(Inner {
            value: RefCell::new(value),
            subscribers: Subscribers::default(),
        }))
    }

    /// Read the value. Inside a render this subscribes the component.
    pub fn with<R>(&self, read: impl FnOnce(&T) -> R) -> R {
        self.0.subscribers.track();
        read(&self.0.value.borrow())
    }

    /// Change the value and re-render the components that read it.
    pub fn update<R>(&self, update: impl FnOnce(&mut T) -> R) -> R {
        let result = update(&mut self.0.value.borrow_mut());
        self.0.subscribers.notify();
        result
    }
}
