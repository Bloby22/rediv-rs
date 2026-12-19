//! Shared reactive value handles.

use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone)]
pub struct Signal<T>(Rc<RefCell<T>>);

impl<T> Signal<T> {
    pub fn new(value: T) -> Self {
        Self(Rc::new(RefCell::new(value)))
    }

    pub fn get(&self) -> T
    where
        T: Clone,
    {
        self.0.borrow().clone()
    }

    pub fn set(&self, value: T) {
        *self.0.borrow_mut() = value;
    }

    pub fn update(&self, update: impl FnOnce(&mut T)) {
        update(&mut self.0.borrow_mut());
    }
}
