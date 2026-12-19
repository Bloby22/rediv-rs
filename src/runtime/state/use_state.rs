//! Local mutable state handles.

use std::cell::RefCell;
use std::rc::Rc;

pub struct State<T> {
    value: Rc<RefCell<T>>,
    update: Option<Rc<dyn Fn()>>,
}

impl<T> Clone for State<T> {
    fn clone(&self) -> Self {
        Self {
            value: self.value.clone(),
            update: self.update.clone(),
        }
    }
}

impl<T> State<T> {
    pub fn new(value: T) -> Self {
        Self {
            value: Rc::new(RefCell::new(value)),
            update: None,
        }
    }

    pub fn get(&self) -> T
    where
        T: Clone,
    {
        self.value.borrow().clone()
    }

    pub fn set(&self, value: T) {
        *self.value.borrow_mut() = value;
        if let Some(update) = &self.update {
            let update = update.clone();
            crate::runtime::scheduler::schedule(move || update());
        }
    }

    pub fn update(&self, update_value: impl FnOnce(&mut T)) {
        update_value(&mut self.value.borrow_mut());
        if let Some(update) = &self.update {
            let update = update.clone();
            crate::runtime::scheduler::schedule(move || update());
        }
    }
}

pub fn use_state<T: 'static>(initial: impl FnOnce() -> T) -> State<T> {
    if let Some(context) = crate::runtime::hooks::current_context() {
        let (value, update) = context.state(initial);
        State { value, update }
    } else {
        State::new(initial())
    }
}
