//! Which mounted components have read a shared value.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use crate::runtime::{hooks, scheduler};

/// The components to re-render when a value changes. Only weak references
/// are kept, so an unmounted component drops off by itself.
#[derive(Default)]
pub(crate) struct Subscribers(RefCell<Vec<Weak<dyn Fn()>>>);

impl Subscribers {
    /// Remember the component being rendered, if there is one.
    pub(crate) fn track(&self) {
        let Some(update) = hooks::current_update() else {
            return;
        };
        let update = Rc::downgrade(&update);
        let mut list = self.0.borrow_mut();
        list.retain(|known| known.strong_count() > 0);
        if !list.iter().any(|known| known.ptr_eq(&update)) {
            list.push(update);
        }
    }

    /// Schedule a re-render of every subscribed component. The one rendering
    /// right now is skipped: a write during its own render must not loop.
    pub(crate) fn notify(&self) {
        let rendering = hooks::current_update();
        let live: Vec<Rc<dyn Fn()>> = self.0.borrow().iter().filter_map(Weak::upgrade).collect();
        for update in live {
            if rendering
                .as_ref()
                .is_some_and(|current| Rc::ptr_eq(current, &update))
            {
                continue;
            }
            scheduler::schedule(move || update());
        }
    }
}
