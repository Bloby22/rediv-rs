//! An in-memory response cache with TTL, LRU eviction and
//! stale-while-revalidate decisions.
//!
//! Time is injected as millisecond timestamps (`now_ms`) instead of
//! read from a clock, so expiry behaviour is fully testable and the
//! same code works with `Date.now()` in the browser. [`now_ms`] is
//! provided for native callers who just want the wall clock.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::request::Request;
use crate::response::Response;

/// Current wall-clock time in milliseconds since the Unix epoch.
pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as u64)
        .unwrap_or(0)
}

/// What a cache lookup decided.
#[derive(Clone, Debug, PartialEq)]
pub enum CacheDecision {
    /// Cached and within its TTL: serve it, no network needed.
    Fresh(Response),
    /// Cached but past its TTL, still inside the stale window: serve
    /// it immediately and revalidate in the background
    /// (stale-while-revalidate).
    Stale(Response),
    /// Nothing usable cached: fetch from the network.
    Miss,
}

impl CacheDecision {
    /// The cached response, if any (fresh or stale).
    pub fn response(&self) -> Option<&Response> {
        match self {
            CacheDecision::Fresh(response) | CacheDecision::Stale(response) => Some(response),
            CacheDecision::Miss => None,
        }
    }

    /// Whether the cached copy can be served without any fetch.
    pub fn is_fresh(&self) -> bool {
        matches!(self, CacheDecision::Fresh(_))
    }

    /// Whether a network fetch should happen: always on a miss, and in
    /// the background for a stale entry.
    pub fn needs_revalidate(&self) -> bool {
        !self.is_fresh()
    }
}

struct Entry {
    key: String,
    response: Response,
    stored_at_ms: u64,
}

/// A bounded in-memory cache of responses, keyed by
/// [`Request::effective_cache_key`] (or any string you like).
///
/// Entries are fresh for `ttl`, then stale-but-servable for an
/// additional `stale_window`, then gone. When full, the
/// least-recently-used entry is evicted; lookups count as use.
pub struct ResponseCache {
    max_entries: usize,
    ttl: Duration,
    stale_window: Duration,
    entries: Vec<Entry>, // front = least recently used
}

impl ResponseCache {
    /// A cache holding at most `max_entries` responses, fresh for
    /// `ttl`, with no stale window. `max_entries` of 0 stores nothing.
    pub fn new(max_entries: usize, ttl: Duration) -> Self {
        ResponseCache {
            max_entries,
            ttl,
            stale_window: Duration::ZERO,
            entries: Vec::new(),
        }
    }

    /// Also serve entries stale for this long after the TTL expires
    /// while revalidating (see [`CacheDecision::Stale`]).
    pub fn with_stale_window(mut self, stale_window: Duration) -> Self {
        self.stale_window = stale_window;
        self
    }

    /// Look up `key` at time `now_ms`, refreshing its recency.
    /// Expired entries are removed and reported as
    /// [`CacheDecision::Miss`].
    pub fn lookup(&mut self, key: &str, now_ms: u64) -> CacheDecision {
        let Some(index) = self.entries.iter().position(|entry| entry.key == key) else {
            return CacheDecision::Miss;
        };
        let age_ms = now_ms.saturating_sub(self.entries[index].stored_at_ms);
        let ttl_ms = self.ttl.as_millis() as u64;
        let stale_until_ms = ttl_ms + self.stale_window.as_millis() as u64;
        if age_ms > stale_until_ms {
            self.entries.remove(index);
            return CacheDecision::Miss;
        }
        // Move to the back: most recently used.
        let entry = self.entries.remove(index);
        let response = entry.response.clone();
        self.entries.push(entry);
        if age_ms <= ttl_ms {
            CacheDecision::Fresh(response)
        } else {
            CacheDecision::Stale(response)
        }
    }

    /// The cached response only if it is still fresh at `now_ms`.
    pub fn get_fresh(&mut self, key: &str, now_ms: u64) -> Option<Response> {
        match self.lookup(key, now_ms) {
            CacheDecision::Fresh(response) => Some(response),
            _ => None,
        }
    }

    /// Store `response` under `key` at time `now_ms`, replacing any
    /// existing entry and evicting least-recently-used entries beyond
    /// capacity.
    pub fn put(&mut self, key: impl Into<String>, response: Response, now_ms: u64) {
        if self.max_entries == 0 {
            return;
        }
        let key = key.into();
        self.entries.retain(|entry| entry.key != key);
        self.entries.push(Entry {
            key,
            response,
            stored_at_ms: now_ms,
        });
        while self.entries.len() > self.max_entries {
            self.entries.remove(0);
        }
    }

    /// Store the response to `request` under its effective cache key,
    /// if caching it is appropriate: cacheable method (`GET`/`HEAD`),
    /// status 200, and no `Cache-Control: no-store`/`no-cache`.
    /// Returns whether it was stored.
    pub fn put_response(&mut self, request: &Request, response: &Response, now_ms: u64) -> bool {
        if !request.is_cacheable() || response.status != 200 {
            return false;
        }
        if let Some(control) = response.header("Cache-Control") {
            let control = control.to_ascii_lowercase();
            if control.contains("no-store") || control.contains("no-cache") {
                return false;
            }
        }
        self.put(request.effective_cache_key(), response.clone(), now_ms);
        true
    }

    /// Drop one entry. Returns whether it existed.
    pub fn invalidate(&mut self, key: &str) -> bool {
        let before = self.entries.len();
        self.entries.retain(|entry| entry.key != key);
        self.entries.len() != before
    }

    /// Drop every entry.
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Drop entries that are past their stale window at `now_ms`.
    pub fn prune(&mut self, now_ms: u64) {
        let stale_until_ms = (self.ttl.as_millis() + self.stale_window.as_millis()) as u64;
        self.entries
            .retain(|entry| now_ms.saturating_sub(entry.stored_at_ms) <= stale_until_ms);
    }

    /// Number of stored entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether nothing is stored.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
