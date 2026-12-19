//! Cloneable shared state container.

use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone)]
pub struct Store<T>(Rc<RefCell<T>>);

impl<T> Store<T> {
    pub fn new(value: T) -> Self {
        Self(Rc::new(RefCell::new(value)))
    }

    pub fn with<R>(&self, read: impl FnOnce(&T) -> R) -> R {
        read(&self.0.borrow())
    }

    pub fn update<R>(&self, update: impl FnOnce(&mut T) -> R) -> R {
        update(&mut self.0.borrow_mut())
    }
}
