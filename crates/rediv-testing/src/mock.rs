//! Mock/spy closures: record every call's argument, stub return
//! values, assert on the recording afterwards.
//!
//! ```rust
//! use rediv_testing::MockFn;
//!
//! let save = MockFn::stub(());
//! save.call("draft".to_string());
//! save.call("final".to_string());
//!
//! assert_eq!(save.call_count(), 2);
//! assert!(save.called_with(&"final".to_string()));
//! save.assert_called_times(2);
//! ```
//!
//! A `MockFn` is a cloneable handle: clone it into the component's
//! handler, keep the original in the test.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::fmt::Debug;
use std::rc::Rc;

use crate::vnode::Event;

struct Inner<A, R> {
    calls: Vec<A>,
    implementation: Box<dyn FnMut(A) -> R>,
}

/// A recording closure with a stubbed or real implementation.
pub struct MockFn<A, R> {
    inner: Rc<RefCell<Inner<A, R>>>,
}

impl<A, R> Clone for MockFn<A, R> {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
        }
    }
}

impl<A: Clone, R> MockFn<A, R> {
    /// A spy wrapping a real implementation: calls are recorded and
    /// forwarded.
    pub fn new<F>(implementation: F) -> Self
    where
        F: FnMut(A) -> R + 'static,
    {
        Self {
            inner: Rc::new(RefCell::new(Inner {
                calls: Vec::new(),
                implementation: Box::new(implementation),
            })),
        }
    }

    /// Call the mock, recording the argument.
    pub fn call(&self, arg: A) -> R {
        let mut inner = self.inner.borrow_mut();
        inner.calls.push(arg.clone());
        (inner.implementation)(arg)
    }

    /// Every recorded argument, in call order.
    pub fn calls(&self) -> Vec<A> {
        self.inner.borrow().calls.clone()
    }

    /// How many times the mock was called.
    pub fn call_count(&self) -> usize {
        self.inner.borrow().calls.len()
    }

    /// Whether the mock was called at least once.
    pub fn was_called(&self) -> bool {
        self.call_count() > 0
    }

    /// The most recent argument, if any.
    pub fn last_call(&self) -> Option<A> {
        self.inner.borrow().calls.last().cloned()
    }

    /// Forget all recorded calls (the implementation stays).
    pub fn reset(&self) {
        self.inner.borrow_mut().calls.clear();
    }
}

impl<A: Clone + PartialEq, R> MockFn<A, R> {
    /// Whether the mock was ever called with exactly this argument.
    pub fn called_with(&self, arg: &A) -> bool {
        self.inner.borrow().calls.iter().any(|call| call == arg)
    }
}

impl<A: Clone + Debug, R> MockFn<A, R> {
    /// Assert the exact call count, showing the recorded calls on failure.
    pub fn assert_called_times(&self, expected: usize) {
        let calls = self.calls();
        assert_eq!(
            calls.len(),
            expected,
            "expected mock to be called {expected} time(s), calls were {calls:?}"
        );
    }

    /// Assert the mock was called at least once.
    pub fn assert_called(&self) {
        assert!(
            self.was_called(),
            "expected mock to have been called, but it never was"
        );
    }

    /// Assert the mock was never called, showing the calls on failure.
    pub fn assert_not_called(&self) {
        let calls = self.calls();
        assert!(
            calls.is_empty(),
            "expected mock not to be called, calls were {calls:?}"
        );
    }
}

impl<A: Clone + PartialEq + Debug, R> MockFn<A, R> {
    /// Assert the mock was called with this argument at least once.
    pub fn assert_called_with(&self, arg: &A) {
        assert!(
            self.called_with(arg),
            "expected mock to be called with {arg:?}, calls were {:?}",
            self.calls()
        );
    }
}

impl<A: Clone, R: Clone + 'static> MockFn<A, R> {
    /// A stub that always returns `value`.
    pub fn stub(value: R) -> Self {
        Self::new(move |_| value.clone())
    }

    /// A stub returning the values in sequence; once the sequence is
    /// exhausted the last value repeats. Panics on an empty sequence.
    pub fn sequence(values: Vec<R>) -> Self {
        assert!(
            !values.is_empty(),
            "MockFn::sequence needs at least one value"
        );
        let mut queue: VecDeque<R> = values.into();
        Self::new(move |_| {
            if queue.len() > 1 {
                queue.pop_front().expect("queue checked non-empty")
            } else {
                queue.front().expect("queue checked non-empty").clone()
            }
        })
    }
}

impl<R: Clone + 'static> MockFn<(), R> {
    /// Call a no-argument mock.
    pub fn call0(&self) -> R {
        self.call(())
    }
}

impl MockFn<String, ()> {
    /// An event handler that records each event's kind into this
    /// mock: `el("button").on_click(spy.as_event_handler())`, then
    /// assert `spy.called_with(&"click".to_string())`.
    pub fn as_event_handler(&self) -> impl FnMut(&Event) + 'static {
        let mock = self.clone();
        move |event: &Event| mock.call(event.kind.clone())
    }
}

impl MockFn<Event, ()> {
    /// An event handler that records the whole synthetic event,
    /// for asserting on `value` / `key` / `checked`.
    pub fn as_event_recorder(&self) -> impl FnMut(&Event) + 'static {
        let mock = self.clone();
        move |event: &Event| mock.call(event.clone())
    }
}

/// Shorthand for a recording stub returning `()`: `let on_save = spy();`
pub fn spy<A: Clone>() -> MockFn<A, ()> {
    MockFn::stub(())
}
