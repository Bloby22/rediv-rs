//! A log of network requests the app made — records only.
//!
//! This crate performs no networking and intercepts nothing; the app's
//! fetch layer (or `rediv-fetch`, if used) reports each finished
//! request here so the panel can show timings and failures next to
//! renders and state changes.

use std::collections::VecDeque;

use crate::snapshot::{clean_ms, format_duration_ms};

/// One finished (or failed) request.
#[derive(Clone, Debug, PartialEq)]
pub struct RequestRecord {
    /// HTTP method, e.g. `GET`. Stored as given; filtering is
    /// case-insensitive.
    pub method: String,
    /// Request URL.
    pub url: String,
    /// HTTP status, or `None` when no response arrived (network
    /// error, abort, …).
    pub status: Option<u16>,
    /// Injected start timestamp in milliseconds.
    pub started_at_ms: f64,
    /// How long the request took, in milliseconds.
    pub duration_ms: f64,
    /// Error description when the request failed before/without a
    /// usable response.
    pub error: Option<String>,
    /// Request body size in bytes, if known.
    pub request_bytes: Option<u64>,
    /// Response body size in bytes, if known.
    pub response_bytes: Option<u64>,
}

impl RequestRecord {
    /// A request that finished with `status` (pass `None` when no
    /// response arrived).
    pub fn new(
        method: impl Into<String>,
        url: impl Into<String>,
        status: Option<u16>,
        started_at_ms: f64,
        duration_ms: f64,
    ) -> Self {
        Self {
            method: method.into(),
            url: url.into(),
            status,
            started_at_ms: clean_ms(started_at_ms),
            duration_ms: clean_ms(duration_ms).max(0.0),
            error: None,
            request_bytes: None,
            response_bytes: None,
        }
    }

    /// Attach an error description.
    pub fn with_error(mut self, error: impl Into<String>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Attach request/response body sizes in bytes.
    pub fn with_sizes(mut self, request_bytes: Option<u64>, response_bytes: Option<u64>) -> Self {
        self.request_bytes = request_bytes;
        self.response_bytes = response_bytes;
        self
    }

    /// Injected timestamp at which the request finished.
    pub fn ended_at_ms(&self) -> f64 {
        self.started_at_ms + self.duration_ms
    }

    /// Whether a 2xx/3xx response arrived and no error was recorded.
    pub fn is_success(&self) -> bool {
        self.error.is_none() && matches!(self.status, Some(200..=399))
    }

    /// Whether the request failed: an error was recorded, no response
    /// arrived, or the status is 4xx/5xx.
    pub fn is_error(&self) -> bool {
        !self.is_success()
    }

    /// `GET /api/todos -> 200 in 12.3 ms` (or `-> failed: …`).
    pub fn format(&self) -> String {
        let outcome = match (&self.error, self.status) {
            (Some(error), _) => format!("failed: {error}"),
            (None, Some(status)) => status.to_string(),
            (None, None) => "no response".to_string(),
        };
        format!(
            "{} {} -> {} in {}",
            self.method,
            self.url,
            outcome,
            format_duration_ms(self.duration_ms),
        )
    }
}

/// Aggregate statistics over the held request records.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NetworkSummary {
    /// Total held requests.
    pub total: usize,
    /// Requests that succeeded (2xx/3xx, no error).
    pub succeeded: usize,
    /// Requests that failed.
    pub failed: usize,
    /// Mean duration in milliseconds (`0` when empty).
    pub avg_duration_ms: f64,
    /// Slowest duration in milliseconds (`0` when empty).
    pub max_duration_ms: f64,
    /// Sum of known response body sizes in bytes.
    pub total_response_bytes: u64,
    /// URL of the slowest request, if any.
    pub slowest_url: Option<String>,
}

/// Default number of request records kept before the oldest are
/// dropped.
pub const DEFAULT_NETWORK_CAPACITY: usize = 200;

/// Bounded log of request records.
#[derive(Clone, Debug)]
pub struct NetworkLog {
    records: VecDeque<RequestRecord>,
    capacity: usize,
    dropped: usize,
}

impl Default for NetworkLog {
    fn default() -> Self {
        Self::new()
    }
}

impl NetworkLog {
    /// A log keeping the last [`DEFAULT_NETWORK_CAPACITY`] records.
    pub fn new() -> Self {
        Self::with_capacity(DEFAULT_NETWORK_CAPACITY)
    }

    /// A log keeping the last `capacity` records. A capacity of `0`
    /// records nothing.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            records: VecDeque::new(),
            capacity,
            dropped: 0,
        }
    }

    /// Record a finished request. Returns `false` when the capacity
    /// is `0` and nothing was stored.
    pub fn record(&mut self, record: RequestRecord) -> bool {
        if self.capacity == 0 {
            self.dropped += 1;
            return false;
        }
        if self.records.len() == self.capacity {
            self.records.pop_front();
            self.dropped += 1;
        }
        self.records.push_back(record);
        true
    }

    /// Held records, oldest first.
    pub fn records(&self) -> impl Iterator<Item = &RequestRecord> {
        self.records.iter()
    }

    /// How many records are held.
    pub fn len(&self) -> usize {
        self.records.len()
    }

    /// Whether no records are held.
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// How many records were dropped because the log was full.
    pub fn dropped(&self) -> usize {
        self.dropped
    }

    /// Forget all records.
    pub fn clear(&mut self) {
        self.records.clear();
        self.dropped = 0;
    }

    /// Failed requests, oldest first.
    pub fn failed(&self) -> Vec<&RequestRecord> {
        self.records.iter().filter(|r| r.is_error()).collect()
    }

    /// Requests with this method (case-insensitive).
    pub fn by_method(&self, method: &str) -> Vec<&RequestRecord> {
        self.records
            .iter()
            .filter(|r| r.method.eq_ignore_ascii_case(method))
            .collect()
    }

    /// Requests whose status is at least `min_status` (e.g. `400`
    /// for client+server errors). Records without a status are
    /// excluded.
    pub fn by_min_status(&self, min_status: u16) -> Vec<&RequestRecord> {
        self.records
            .iter()
            .filter(|r| r.status.is_some_and(|status| status >= min_status))
            .collect()
    }

    /// The `limit` slowest requests, slowest first.
    pub fn slowest(&self, limit: usize) -> Vec<&RequestRecord> {
        let mut records: Vec<&RequestRecord> = self.records.iter().collect();
        records.sort_by(|a, b| {
            b.duration_ms
                .partial_cmp(&a.duration_ms)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.url.cmp(&b.url))
        });
        records.truncate(limit);
        records
    }

    /// Aggregate statistics over the held records.
    pub fn summary(&self) -> NetworkSummary {
        let total = self.records.len();
        let succeeded = self.records.iter().filter(|r| r.is_success()).count();
        let total_duration: f64 = self.records.iter().map(|r| r.duration_ms).sum();
        let slowest = self.slowest(1).into_iter().next();
        NetworkSummary {
            total,
            succeeded,
            failed: total - succeeded,
            avg_duration_ms: if total == 0 {
                0.0
            } else {
                total_duration / total as f64
            },
            max_duration_ms: slowest.map_or(0.0, |r| r.duration_ms),
            total_response_bytes: self.records.iter().filter_map(|r| r.response_bytes).sum(),
            slowest_url: slowest.map(|r| r.url.clone()),
        }
    }

    /// Summary line plus one line per request.
    pub fn report_text(&self) -> String {
        if self.records.is_empty() {
            return "(no requests recorded)".to_string();
        }
        let summary = self.summary();
        let mut lines = vec![format!(
            "{} requests, {} ok, {} failed, avg {}, max {}",
            summary.total,
            summary.succeeded,
            summary.failed,
            format_duration_ms(summary.avg_duration_ms),
            format_duration_ms(summary.max_duration_ms),
        )];
        lines.extend(self.records.iter().map(RequestRecord::format));
        lines.join("\n")
    }
}
