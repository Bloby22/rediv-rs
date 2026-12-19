//! Mutable reference hook entry point.

use std::cell::RefCell;
use std::rc::Rc;

pub fn use_ref<T>(value: T) -> Rc<RefCell<T>> {
    Rc::new(RefCell::new(value))
}
