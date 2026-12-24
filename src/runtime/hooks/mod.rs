//! Component lifecycle hooks.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub mod use_effect;
pub mod use_future;
pub mod use_memo;
pub mod use_ref;

pub use use_effect::{use_effect, use_effect_with};
pub use use_future::use_future;
pub use use_memo::use_memo;
pub use use_ref::use_ref;

/// Where an effect keeps the closure that undoes it.
type Cleanup = Rc<RefCell<Option<Box<dyn FnOnce()>>>>;

#[derive(Default)]
pub struct HookContext {
    cleanups: RefCell<Vec<Cleanup>>,
    slots: RefCell<Vec<Rc<dyn Any>>>,
    cursor: Cell<usize>,
    update: RefCell<Option<Rc<dyn Fn()>>>,
    effects: RefCell<Vec<Box<dyn FnOnce()>>>,
}

impl HookContext {
    pub fn set_update(&self, update: Rc<dyn Fn()>) {
        *self.update.borrow_mut() = Some(update);
    }

    pub(crate) fn queue_effect(&self, effect: Box<dyn FnOnce()>) {
        self.effects.borrow_mut().push(effect);
    }

    pub(crate) fn flush_effects(&self) {
        for effect in std::mem::take(&mut *self.effects.borrow_mut()) {
            effect();
        }
    }

    pub(crate) fn new_cleanup(&self) -> Cleanup {
        let cleanup = Cleanup::default();
        self.cleanups.borrow_mut().push(cleanup.clone());
        cleanup
    }

    /// Undo every effect, for unmounting. Effects still queued are dropped.
    pub(crate) fn run_cleanups(&self) {
        self.effects.borrow_mut().clear();
        for cleanup in std::mem::take(&mut *self.cleanups.borrow_mut()) {
            let cleanup = cleanup.borrow_mut().take();
            if let Some(cleanup) = cleanup {
                cleanup();
            }
        }
    }

    pub(crate) fn state<T: 'static>(
        &self,
        initial: impl FnOnce() -> T,
    ) -> (Rc<RefCell<T>>, Option<Rc<dyn Fn()>>) {
        let index = self.cursor.get();
        self.cursor.set(index + 1);
        let mut slots = self.slots.borrow_mut();
        let value = if index < slots.len() {
            Rc::downcast::<RefCell<T>>(slots[index].clone())
                .unwrap_or_else(|_| panic!("hook type changed at position {index}"))
        } else {
            let value = Rc::new(RefCell::new(initial()));
            slots.push(value.clone());
            value
        };
        (value, self.update.borrow().clone())
    }
}

thread_local! {
    static ACTIVE_CONTEXT: RefCell<Vec<Rc<HookContext>>> = const { RefCell::new(Vec::new()) };
}

pub fn with_hook_context<T>(context: Rc<HookContext>, render: impl FnOnce() -> T) -> T {
    context.cursor.set(0);
    ACTIVE_CONTEXT.with(|contexts| contexts.borrow_mut().push(context));
    let guard = ContextGuard;
    let result = render();
    drop(guard);
    result
}

pub(crate) fn current_context() -> Option<Rc<HookContext>> {
    ACTIVE_CONTEXT.with(|contexts| contexts.borrow().last().cloned())
}

/// The re-render callback of the component being rendered.
pub(crate) fn current_update() -> Option<Rc<dyn Fn()>> {
    current_context().and_then(|context| context.update.borrow().clone())
}

struct ContextGuard;

impl Drop for ContextGuard {
    fn drop(&mut self) {
        ACTIVE_CONTEXT.with(|contexts| {
            contexts.borrow_mut().pop();
        });
    }
}
