//! The query state machine behind data-fetching UI.
//!
//! [`Query`] tracks one resource through idle → loading → success /
//! error, keeps the previous data visible while refetching, and knows
//! when data is stale enough to refetch. Time is injected as
//! millisecond timestamps, like [`crate::ResponseCache`], so behaviour
//! is testable without a clock. On wasm32 the `use_query` helper wires
//! this into a Rediv `State`; natively it is a plain state machine you
//! can drive from any transport.

use std::time::Duration;

use crate::error::Error;

/// The state of one fetched resource.
///
/// `Loading` and `Error` carry the previous successful data (if any)
/// so a UI can keep showing it instead of flashing a spinner or an
/// empty error screen on refetch.
#[derive(Clone, Debug, PartialEq)]
pub enum QueryState<T> {
    /// Never fetched.
    Idle,
    /// A fetch is in flight.
    Loading {
        /// Data from the last successful fetch, if any.
        previous: Option<T>,
    },
    /// The last fetch succeeded.
    Success {
        /// The fetched data.
        data: T,
        /// When it was fetched (injected clock, milliseconds).
        fetched_at_ms: u64,
    },
    /// The last fetch failed.
    Error {
        /// What went wrong.
        error: Error,
        /// Data from the last successful fetch, if any.
        previous: Option<T>,
        /// When it failed (injected clock, milliseconds).
        failed_at_ms: u64,
    },
}

impl<T> QueryState<T> {
    /// The best data available to show: fresh data on success, the
    /// previous data while loading or after an error.
    pub fn data(&self) -> Option<&T> {
        match self {
            QueryState::Idle => None,
            QueryState::Loading { previous } => previous.as_ref(),
            QueryState::Success { data, .. } => Some(data),
            QueryState::Error { previous, .. } => previous.as_ref(),
        }
    }

    /// The error, if the last fetch failed.
    pub fn error(&self) -> Option<&Error> {
        match self {
            QueryState::Error { error, .. } => Some(error),
            _ => None,
        }
    }

    /// Whether a fetch is in flight.
    pub fn is_loading(&self) -> bool {
        matches!(self, QueryState::Loading { .. })
    }

    /// Whether the last fetch succeeded.
    pub fn is_success(&self) -> bool {
        matches!(self, QueryState::Success { .. })
    }

    /// Whether the last fetch failed.
    pub fn is_error(&self) -> bool {
        matches!(self, QueryState::Error { .. })
    }

    /// Whether nothing has been fetched yet.
    pub fn is_idle(&self) -> bool {
        matches!(self, QueryState::Idle)
    }
}

/// A [`QueryState`] plus the staleness policy for refetch decisions.
#[derive(Clone, Debug, PartialEq)]
pub struct Query<T> {
    state: QueryState<T>,
    stale_after: Duration,
}

impl<T> Query<T> {
    /// A new idle query whose data goes stale after `stale_after`.
    pub fn new(stale_after: Duration) -> Self {
        Query {
            state: QueryState::Idle,
            stale_after,
        }
    }

    /// The current state.
    pub fn state(&self) -> &QueryState<T> {
        &self.state
    }

    /// Consume the query, keeping just the state (e.g. to store it in
    /// a Rediv `State`).
    pub fn into_state(self) -> QueryState<T> {
        self.state
    }

    /// The best data available to show; see [`QueryState::data`].
    pub fn data(&self) -> Option<&T> {
        self.state.data()
    }

    /// Whether a fetch is in flight.
    pub fn is_loading(&self) -> bool {
        self.state.is_loading()
    }

    /// Move to `Loading`, keeping previous data. Returns `false`
    /// without changing anything if a fetch is already in flight —
    /// use it as the guard against duplicate requests.
    pub fn begin_fetch(&mut self) -> bool {
        if self.state.is_loading() {
            return false;
        }
        let previous = match std::mem::replace(&mut self.state, QueryState::Idle) {
            QueryState::Success { data, .. } => Some(data),
            QueryState::Error { previous, .. } => previous,
            _ => None,
        };
        self.state = QueryState::Loading { previous };
        true
    }

    /// Record a successful fetch at `now_ms`.
    pub fn succeed(&mut self, data: T, now_ms: u64) {
        self.state = QueryState::Success {
            data,
            fetched_at_ms: now_ms,
        };
    }

    /// Record a failed fetch at `now_ms`, keeping previous data.
    pub fn fail(&mut self, error: Error, now_ms: u64) {
        let previous = match std::mem::replace(&mut self.state, QueryState::Idle) {
            QueryState::Success { data, .. } => Some(data),
            QueryState::Loading { previous } => previous,
            QueryState::Error { previous, .. } => previous,
            QueryState::Idle => None,
        };
        self.state = QueryState::Error {
            error,
            previous,
            failed_at_ms: now_ms,
        };
    }

    /// Back to `Idle`, forgetting data and errors.
    pub fn reset(&mut self) {
        self.state = QueryState::Idle;
    }

    /// Age of the successful data at `now_ms`, if there is any.
    pub fn age_ms(&self, now_ms: u64) -> Option<u64> {
        match &self.state {
            QueryState::Success { fetched_at_ms, .. } => {
                Some(now_ms.saturating_sub(*fetched_at_ms))
            }
            _ => None,
        }
    }

    /// Whether successful data is older than the staleness window at
    /// `now_ms`. `false` when there is no successful data.
    pub fn is_stale(&self, now_ms: u64) -> bool {
        match self.age_ms(now_ms) {
            Some(age_ms) => age_ms > self.stale_after.as_millis() as u64,
            None => false,
        }
    }

    /// Whether a (re)fetch should start at `now_ms`: yes when idle,
    /// after an error, or when data is stale; never while already
    /// loading.
    pub fn needs_refetch(&self, now_ms: u64) -> bool {
        match &self.state {
            QueryState::Idle | QueryState::Error { .. } => true,
            QueryState::Loading { .. } => false,
            QueryState::Success { .. } => self.is_stale(now_ms),
        }
    }

    /// Like [`Query::needs_refetch`], but `force` also refetches fresh
    /// data (still never while loading).
    pub fn should_fetch(&self, now_ms: u64, force: bool) -> bool {
        if self.state.is_loading() {
            return false;
        }
        force || self.needs_refetch(now_ms)
    }
}

impl<T> Default for Query<T> {
    /// Idle, stale after 30 seconds.
    fn default() -> Self {
        Query::new(Duration::from_secs(30))
    }
}
