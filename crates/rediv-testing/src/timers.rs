//! Deterministic fake timers: a manually advanced clock with
//! `set_timeout` / `set_interval`, in the Jest fake-timers spirit.
//!
//! Nothing here sleeps or reads the real clock. Time only moves when
//! the test says so, callbacks fire in due-time order (ties broken by
//! registration order), and callbacks may schedule or clear timers —
//! including themselves — while running.
//!
//! ```rust
//! use rediv_testing::FakeTimers;
//! use std::cell::Cell;
//! use std::rc::Rc;
//!
//! let timers = FakeTimers::new();
//! let ticks = Rc::new(Cell::new(0));
//! let in_timer = ticks.clone();
//! timers.set_interval(100, move || in_timer.set(in_timer.get() + 1));
//!
//! timers.advance(350);
//! assert_eq!(ticks.get(), 3);
//! assert_eq!(timers.now(), 350);
//! ```

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

/// Identifier of a scheduled timer, for clearing it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TimerId(u64);

type Callback = Rc<RefCell<dyn FnMut()>>;

struct Timer {
    id: TimerId,
    due: u64,
    interval: Option<u64>,
    callback: Callback,
}

#[derive(Default)]
struct Inner {
    now: u64,
    next_id: u64,
    timers: Vec<Timer>,
}

/// Why running timers stopped early.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TimerError {
    /// The firing guard tripped — almost certainly a timer that
    /// reschedules itself forever (a zero-delay interval, or
    /// `run_all` on a live interval).
    LoopGuard {
        /// Firings performed before giving up.
        fired: usize,
        /// The configured limit.
        limit: usize,
    },
}

impl fmt::Display for TimerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LoopGuard { fired, limit } => write!(
                f,
                "fake timers fired {fired} callbacks and hit the loop guard ({limit}); \
                 a timer is probably rescheduling itself forever"
            ),
        }
    }
}

impl std::error::Error for TimerError {}

/// Default maximum firings for one `advance` / `run_all` call.
pub const DEFAULT_LOOP_GUARD: usize = 10_000;

/// A cloneable fake clock. Clones share the same timers, so a
/// component can hold one handle while the test advances another.
#[derive(Clone, Default)]
pub struct FakeTimers {
    inner: Rc<RefCell<Inner>>,
    loop_guard: usize,
}

impl FakeTimers {
    /// A clock starting at 0 ms with no timers.
    pub fn new() -> Self {
        Self {
            inner: Rc::new(RefCell::new(Inner::default())),
            loop_guard: DEFAULT_LOOP_GUARD,
        }
    }

    /// Set the maximum firings per `advance`/`run_all` before the
    /// loop guard trips. Applies to this handle.
    pub fn with_loop_guard(mut self, limit: usize) -> Self {
        self.loop_guard = limit;
        self
    }

    /// Current fake time in milliseconds.
    pub fn now(&self) -> u64 {
        self.inner.borrow().now
    }

    /// Number of pending timers.
    pub fn pending_count(&self) -> usize {
        self.inner.borrow().timers.len()
    }

    /// Schedule `callback` once, `delay_ms` from now.
    pub fn set_timeout<F>(&self, delay_ms: u64, callback: F) -> TimerId
    where
        F: FnMut() + 'static,
    {
        self.schedule(delay_ms, None, callback)
    }

    /// Schedule `callback` repeatedly every `interval_ms`
    /// (a zero interval is clamped to 1 ms, like browsers).
    /// Rescheduling is drift-free: the next due time is computed
    /// from the previous due time, not from when the callback ran.
    pub fn set_interval<F>(&self, interval_ms: u64, callback: F) -> TimerId
    where
        F: FnMut() + 'static,
    {
        let interval = interval_ms.max(1);
        self.schedule(interval, Some(interval), callback)
    }

    fn schedule<F>(&self, delay_ms: u64, interval: Option<u64>, callback: F) -> TimerId
    where
        F: FnMut() + 'static,
    {
        let mut inner = self.inner.borrow_mut();
        inner.next_id += 1;
        let id = TimerId(inner.next_id);
        let due = inner.now.saturating_add(delay_ms);
        inner.timers.push(Timer {
            id,
            due,
            interval,
            callback: Rc::new(RefCell::new(callback)),
        });
        id
    }

    /// Cancel a pending timer. Returns whether one was removed.
    /// (`clear_timeout` and `clear_interval` are the same operation,
    /// as in browsers.)
    pub fn clear(&self, id: TimerId) -> bool {
        let mut inner = self.inner.borrow_mut();
        let before = inner.timers.len();
        inner.timers.retain(|timer| timer.id != id);
        inner.timers.len() != before
    }

    /// Cancel a timeout; alias of [`FakeTimers::clear`].
    pub fn clear_timeout(&self, id: TimerId) -> bool {
        self.clear(id)
    }

    /// Cancel an interval; alias of [`FakeTimers::clear`].
    pub fn clear_interval(&self, id: TimerId) -> bool {
        self.clear(id)
    }

    /// Cancel every pending timer.
    pub fn clear_all(&self) {
        self.inner.borrow_mut().timers.clear();
    }

    /// Milliseconds until the next timer is due, if any.
    pub fn next_due_in(&self) -> Option<u64> {
        let inner = self.inner.borrow();
        inner
            .timers
            .iter()
            .map(|timer| timer.due.saturating_sub(inner.now))
            .min()
    }

    /// Advance the clock by `ms`, firing every timer that comes due
    /// in order — including timers scheduled by callbacks inside the
    /// window. Returns how many callbacks fired.
    /// Panics if the loop guard trips; see [`FakeTimers::try_advance`].
    pub fn advance(&self, ms: u64) -> usize {
        self.try_advance(ms)
            .unwrap_or_else(|error| panic!("{error}"))
    }

    /// Fallible form of [`FakeTimers::advance`].
    pub fn try_advance(&self, ms: u64) -> Result<usize, TimerError> {
        let target = self.now().saturating_add(ms);
        let fired = self.run_until(target)?;
        self.inner.borrow_mut().now = target;
        Ok(fired)
    }

    /// Fire every timer already due at the current time (including
    /// zero-delay timers scheduled while running), without moving
    /// the clock. Returns how many callbacks fired.
    pub fn run_pending(&self) -> usize {
        let now = self.now();
        self.run_until(now)
            .unwrap_or_else(|error| panic!("{error}"))
    }

    /// Advance to and fire the next due timer batch (all timers due
    /// at the earliest due time). Returns whether anything fired.
    pub fn advance_to_next(&self) -> bool {
        let next = {
            let inner = self.inner.borrow();
            inner.timers.iter().map(|timer| timer.due).min()
        };
        match next {
            None => false,
            Some(due) => {
                let now = self.now();
                self.advance(due.saturating_sub(now));
                true
            }
        }
    }

    /// Fire timers until none remain, advancing the clock to each
    /// due time. A live interval never empties the queue, so this
    /// panics when the loop guard trips — clear intervals first, or
    /// use [`FakeTimers::try_run_all`].
    pub fn run_all(&self) -> usize {
        self.try_run_all().unwrap_or_else(|error| panic!("{error}"))
    }

    /// Fallible form of [`FakeTimers::run_all`].
    pub fn try_run_all(&self) -> Result<usize, TimerError> {
        let mut fired = 0;
        loop {
            let next = {
                let inner = self.inner.borrow();
                inner.timers.iter().map(|timer| timer.due).min()
            };
            let Some(due) = next else {
                return Ok(fired);
            };
            // run_until enforces the guard per call; enforce it across
            // the whole run_all too so an interval cannot slip past by
            // firing once per batch.
            if fired >= self.loop_guard {
                return Err(TimerError::LoopGuard {
                    fired,
                    limit: self.loop_guard,
                });
            }
            fired += self.run_until(due)?;
            self.inner.borrow_mut().now = due.max(self.now());
        }
    }

    fn run_until(&self, target: u64) -> Result<usize, TimerError> {
        let mut fired = 0;
        loop {
            // Pick the earliest due timer (registration order on ties)
            // and prepare it under the borrow, then release the borrow
            // before calling so callbacks can schedule/clear freely.
            let next = {
                let mut inner = self.inner.borrow_mut();
                let candidate = inner
                    .timers
                    .iter()
                    .enumerate()
                    .filter(|(_, timer)| timer.due <= target)
                    .min_by_key(|(_, timer)| (timer.due, timer.id))
                    .map(|(index, _)| index);
                match candidate {
                    None => None,
                    Some(index) => {
                        let due = inner.timers[index].due;
                        inner.now = inner.now.max(due);
                        let callback = inner.timers[index].callback.clone();
                        match inner.timers[index].interval {
                            Some(interval) => {
                                // Reschedule before firing so the
                                // callback can clear itself by id.
                                inner.timers[index].due = due.saturating_add(interval);
                            }
                            None => {
                                inner.timers.remove(index);
                            }
                        }
                        Some(callback)
                    }
                }
            };
            let Some(callback) = next else {
                return Ok(fired);
            };
            if fired >= self.loop_guard {
                return Err(TimerError::LoopGuard {
                    fired,
                    limit: self.loop_guard,
                });
            }
            callback.borrow_mut()();
            fired += 1;
        }
    }
}
