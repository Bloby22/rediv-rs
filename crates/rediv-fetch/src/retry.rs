//! Retry decisions: exponential backoff with deterministic jitter.
//!
//! The policy only *decides* — it returns delays and yes/no answers and
//! never sleeps itself. [`crate::Client`] sleeps between attempts
//! through an injectable sleeper, so tests can assert the exact delays
//! without waiting.

use std::time::Duration;

use crate::error::Error;
use crate::headers::Headers;
use crate::request::Method;

/// How (and whether) to retry a failed request.
///
/// Defaults: up to 3 attempts total, starting at 200 ms, doubling each
/// time up to 5 s, ±20% jitter, retrying statuses 408/429/500/502/503/
/// 504 and transport errors — but only for idempotent methods, so a
/// `POST` is never silently repeated. Jitter is derived from a seed, so
/// a given policy always produces the same delay sequence (handy in
/// tests, and it still spreads retries out because different seeds —
/// e.g. per client or per request — diverge).
#[derive(Clone, Debug, PartialEq)]
pub struct RetryPolicy {
    max_attempts: u32,
    initial_delay: Duration,
    max_delay: Duration,
    multiplier: f64,
    jitter_ratio: f64,
    seed: u64,
    retry_statuses: Vec<u16>,
    retry_non_idempotent: bool,
    retry_transport_errors: bool,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        RetryPolicy {
            max_attempts: 3,
            initial_delay: Duration::from_millis(200),
            max_delay: Duration::from_secs(5),
            multiplier: 2.0,
            jitter_ratio: 0.2,
            seed: 0x2545_F491_4F6C_DD1D,
            retry_statuses: vec![408, 429, 500, 502, 503, 504],
            retry_non_idempotent: false,
            retry_transport_errors: true,
        }
    }
}

impl RetryPolicy {
    /// The default policy (see the type docs).
    pub fn new() -> Self {
        Self::default()
    }

    /// Total attempts including the first try. `1` disables retrying;
    /// values below 1 are clamped to 1.
    pub fn max_attempts(mut self, attempts: u32) -> Self {
        self.max_attempts = attempts.max(1);
        self
    }

    /// Delay before the first retry, before jitter.
    pub fn initial_delay(mut self, delay: Duration) -> Self {
        self.initial_delay = delay;
        self
    }

    /// Upper bound for any single delay, jitter included.
    pub fn max_delay(mut self, delay: Duration) -> Self {
        self.max_delay = delay;
        self
    }

    /// Growth factor per attempt (2.0 = doubling). Clamped to at
    /// least 1.0.
    pub fn multiplier(mut self, multiplier: f64) -> Self {
        self.multiplier = multiplier.max(1.0);
        self
    }

    /// Jitter as a fraction of the delay: `0.2` means ±20%. `0.0`
    /// disables jitter and makes delays exact. Clamped to `0.0..=1.0`.
    pub fn jitter_ratio(mut self, ratio: f64) -> Self {
        self.jitter_ratio = ratio.clamp(0.0, 1.0);
        self
    }

    /// Seed for the jitter generator. Same seed + same attempt number =
    /// same delay, every run.
    pub fn seed(mut self, seed: u64) -> Self {
        self.seed = seed;
        self
    }

    /// Replace the set of retryable HTTP statuses.
    pub fn retry_statuses(mut self, statuses: impl IntoIterator<Item = u16>) -> Self {
        self.retry_statuses = statuses.into_iter().collect();
        self
    }

    /// Also retry non-idempotent methods (`POST`, `PATCH`). Off by
    /// default because repeating them can duplicate side effects.
    pub fn retry_non_idempotent(mut self, allow: bool) -> Self {
        self.retry_non_idempotent = allow;
        self
    }

    /// Retry transport errors and timeouts (no response received). On
    /// by default. Aborted requests are never retried.
    pub fn retry_transport_errors(mut self, allow: bool) -> Self {
        self.retry_transport_errors = allow;
        self
    }

    /// The configured total attempt limit.
    pub fn attempts_limit(&self) -> u32 {
        self.max_attempts
    }

    /// Whether `status` is in the retryable set.
    pub fn is_retryable_status(&self, status: u16) -> bool {
        self.retry_statuses.contains(&status)
    }

    fn method_allowed(&self, method: Method) -> bool {
        method.is_idempotent() || self.retry_non_idempotent
    }

    /// After `attempts_made` attempts produced a response with `status`
    /// for `method`, should another attempt be made?
    pub fn should_retry_status(&self, attempts_made: u32, method: Method, status: u16) -> bool {
        attempts_made < self.max_attempts
            && self.method_allowed(method)
            && self.is_retryable_status(status)
    }

    /// After `attempts_made` attempts failed with `error` for `method`,
    /// should another attempt be made?
    pub fn should_retry_error(&self, attempts_made: u32, method: Method, error: &Error) -> bool {
        if attempts_made >= self.max_attempts || !self.method_allowed(method) {
            return false;
        }
        match error {
            Error::Transport(_) | Error::Timeout => self.retry_transport_errors,
            Error::Status { status, .. } => self.is_retryable_status(*status),
            Error::Decode(_) | Error::Aborted | Error::InvalidRequest(_) => false,
        }
    }

    /// How long to wait before retry number `attempt` (1 = the first
    /// retry, after the first failure). Exponential backoff capped at
    /// `max_delay`, with deterministic jitter from the seed.
    pub fn delay_for_attempt(&self, attempt: u32) -> Duration {
        let exponent = attempt.saturating_sub(1).min(i32::MAX as u32) as i32;
        let base_ms = self.initial_delay.as_secs_f64() * 1000.0 * self.multiplier.powi(exponent);
        let jittered_ms = if self.jitter_ratio > 0.0 {
            let unit = splitmix64(self.seed ^ (attempt as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let fraction = (unit >> 11) as f64 / (1u64 << 53) as f64; // [0, 1)
            let factor = 1.0 - self.jitter_ratio + 2.0 * self.jitter_ratio * fraction;
            base_ms * factor
        } else {
            base_ms
        };
        let capped_ms = jittered_ms.min(self.max_delay.as_secs_f64() * 1000.0);
        Duration::from_secs_f64((capped_ms / 1000.0).max(0.0))
    }

    /// Delay before retry number `attempt`, honouring a `Retry-After`
    /// response header (delta-seconds form) when it asks for a longer
    /// wait than the backoff would. The HTTP-date form of `Retry-After`
    /// is not parsed.
    pub fn delay_for_response(&self, attempt: u32, headers: &Headers) -> Duration {
        let backoff = self.delay_for_attempt(attempt);
        match retry_after(headers) {
            Some(server_delay) => backoff.max(server_delay),
            None => backoff,
        }
    }
}

/// Parse a `Retry-After` header in delta-seconds form (`Retry-After:
/// 120`). Returns `None` when absent or not a plain number of seconds.
pub fn retry_after(headers: &Headers) -> Option<Duration> {
    let value = headers.get("Retry-After")?.trim();
    let seconds: u64 = value.parse().ok()?;
    Some(Duration::from_secs(seconds))
}

/// SplitMix64: tiny deterministic PRNG for jitter.
fn splitmix64(mut state: u64) -> u64 {
    state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}
