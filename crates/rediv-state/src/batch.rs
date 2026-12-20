//! Notification batching: coalesce many changes into one notification.
//!
//! Batching is a thread-local transaction. While a [`batch`] closure runs,
//! atoms and stores still update their values immediately (reads inside the
//! closure see the new values), but subscriber notifications are deferred.
//! When the outermost batch ends, each touched atom/store notifies its
//! subscribers exactly once, with the final value. Batches nest; only the
//! outermost one flushes.
//!
//! Because the transaction is thread-local rather than per-atom, one batch
//! can span several atoms and stores, which is what makes
//! [`Derived::combine`](crate::Derived::combine) recompute once instead of
//! once per source.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

type DeferredNotifications = Vec<(usize, Rc<dyn Fn()>)>;

thread_local! {
    static DEPTH: Cell<usize> = const { Cell::new(0) };
    static PENDING: RefCell<DeferredNotifications> = const { RefCell::new(Vec::new()) };
    static NEXT_ID: Cell<usize> = const { Cell::new(1) };
}

/// Run `f` as one notification transaction and return its result.
///
/// ```rust
/// use rediv_state::{batch, Atom};
/// use std::cell::Cell;
/// use std::rc::Rc;
///
/// let count = Atom::new(0);
/// let seen = Rc::new(Cell::new(0));
/// let seen_in_sub = seen.clone();
/// let _sub = count.subscribe(move |_| seen_in_sub.set(seen_in_sub.get() + 1));
///
/// batch(|| {
///     count.set(1);
///     count.set(2);
///     count.set(3);
/// });
/// assert_eq!(count.get(), 3);
/// assert_eq!(seen.get(), 1); // one notification, with the final value
/// ```
///
/// If `f` panics, the values already written stay written but the deferred
/// notifications are discarded instead of being delivered during unwinding.
pub fn batch<R>(f: impl FnOnce() -> R) -> R {
    DEPTH.with(|depth| depth.set(depth.get() + 1));
    let guard = BatchGuard;
    let result = f();
    drop(guard);
    result
}

struct BatchGuard;

impl Drop for BatchGuard {
    fn drop(&mut self) {
        let outermost = DEPTH.with(|depth| {
            let next = depth.get().saturating_sub(1);
            depth.set(next);
            next == 0
        });
        if !outermost {
            return;
        }
        // Delivering notifications while unwinding could panic again and
        // abort the process; the values are already updated, so dropping
        // the deferred notifications is the safer failure mode.
        if std::thread::panicking() {
            PENDING.with(|pending| pending.borrow_mut().clear());
            return;
        }
        flush();
    }
}

fn flush() {
    loop {
        let pending = PENDING.with(|pending| std::mem::take(&mut *pending.borrow_mut()));
        if pending.is_empty() {
            return;
        }
        for (_, notify) in pending {
            notify();
        }
        // A subscriber may have started (and finished) another batch, or
        // deferred more notifications; loop until nothing is left.
    }
}

pub(crate) fn is_batching() -> bool {
    DEPTH.with(|depth| depth.get() > 0)
}

/// Defer `notify` until the current batch ends. Repeated defers with the
/// same `id` coalesce into the first one, so each atom/store notifies once.
pub(crate) fn defer(id: usize, notify: Rc<dyn Fn()>) {
    PENDING.with(|pending| {
        let mut pending = pending.borrow_mut();
        if !pending.iter().any(|(existing, _)| *existing == id) {
            pending.push((id, notify));
        }
    });
}

/// Unique id for one atom/store, used to coalesce deferred notifications.
pub(crate) fn next_id() -> usize {
    NEXT_ID.with(|next| {
        let id = next.get();
        next.set(id + 1);
        id
    })
}
