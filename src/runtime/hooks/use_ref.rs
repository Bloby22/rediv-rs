//! Mutable reference hook entry point.

use std::cell::RefCell;
use std::rc::Rc;

/// A mutable value that survives re-renders and does not trigger them.
/// `value` is used on the first render only.
pub fn use_ref<T: 'static>(value: T) -> Rc<RefCell<T>> {
    match super::current_context() {
        Some(context) => context.state(|| value).0,
        None => Rc::new(RefCell::new(value)),
    }
}
