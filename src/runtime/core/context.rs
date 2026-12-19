//! Typed values shared by components in a render tree.

use std::any::{Any, TypeId};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

thread_local! {
    static CONTEXTS: RefCell<HashMap<TypeId, Rc<dyn Any>>> = RefCell::new(HashMap::new());
}

pub fn provide_context<T: 'static>(value: T) {
    CONTEXTS.with(|contexts| {
        contexts
            .borrow_mut()
            .insert(TypeId::of::<T>(), Rc::new(value));
    });
}

pub fn use_context<T: Clone + 'static>() -> Option<T> {
    CONTEXTS.with(|contexts| {
        contexts
            .borrow()
            .get(&TypeId::of::<T>())
            .and_then(|value| value.downcast_ref::<T>())
            .cloned()
    })
}
