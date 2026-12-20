//! The event/action log: a bounded ring of timestamped, categorised
//! log entries, plus structured error/panic records.
//!
//! This is an in-app log for the devtools panel, not a replacement for
//! the browser console — the wasm bridge can mirror entries to the
//! console when asked.

use std::collections::VecDeque;
use std::fmt;
use std::str::FromStr;

use crate::snapshot::clean_ms;

/// Severity of a log entry. Ordered: `Debug < Info < Warn < Error`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LogLevel {
    /// Verbose developer detail.
    Debug,
    /// Normal noteworthy events (actions, navigation, …).
    #[default]
    Info,
    /// Something suspicious but recoverable.
    Warn,
    /// Something failed.
    Error,
}

impl LogLevel {
    /// Upper-case label used in formatted output: `DEBUG`, `INFO`,
    /// `WARN`, `ERROR`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Debug => "DEBUG",
            Self::Info => "INFO",
            Self::Warn => "WARN",
            Self::Error => "ERROR",
        }
    }
}

impl fmt::Display for LogLevel {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for LogLevel {
    type Err = String;

    /// Parse `debug` / `info` / `warn` / `warning` / `error`,
    /// case-insensitively.
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "debug" => Ok(Self::Debug),
            "info" => Ok(Self::Info),
            "warn" | "warning" => Ok(Self::Warn),
            "error" => Ok(Self::Error),
            other => Err(format!("unknown log level: {other:?}")),
        }
    }
}

/// One log entry.
#[derive(Clone, Debug, PartialEq)]
pub struct LogEntry {
    /// Monotonic sequence number within the log (starts at 1).
    pub sequence: u64,
    /// Severity.
    pub level: LogLevel,
    /// Category, e.g. `render`, `router`, `fetch`, `action`.
    pub category: String,
    /// The message.
    pub message: String,
    /// Injected timestamp in milliseconds.
    pub at_ms: f64,
}

impl LogEntry {
    /// `[120.0ms] WARN [render] Counter rendered twice`
    pub fn format(&self) -> String {
        format!(
            "[{:.1}ms] {} [{}] {}",
            self.at_ms, self.level, self.category, self.message
        )
    }
}

impl fmt::Display for LogEntry {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.format())
    }
}

/// Filter for querying the log. All set conditions must match.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LogFilter {
    /// Only entries at or above this level.
    pub min_level: Option<LogLevel>,
    /// Only entries in exactly this category.
    pub category: Option<String>,
    /// Only entries whose message contains this text
    /// (case-insensitive).
    pub contains: Option<String>,
}

impl LogFilter {
    /// A filter that matches everything.
    pub fn new() -> Self {
        Self::default()
    }

    /// Require at least this level.
    pub fn min_level(mut self, level: LogLevel) -> Self {
        self.min_level = Some(level);
        self
    }

    /// Require exactly this category.
    pub fn category(mut self, category: impl Into<String>) -> Self {
        self.category = Some(category.into());
        self
    }

    /// Require the message to contain this text (case-insensitive).
    pub fn contains(mut self, text: impl Into<String>) -> Self {
        self.contains = Some(text.into());
        self
    }

    /// Whether `entry` passes this filter.
    pub fn matches(&self, entry: &LogEntry) -> bool {
        if let Some(min_level) = self.min_level {
            if entry.level < min_level {
                return false;
            }
        }
        if let Some(category) = &self.category {
            if entry.category != *category {
                return false;
            }
        }
        if let Some(contains) = &self.contains {
            if !entry
                .message
                .to_lowercase()
                .contains(&contains.to_lowercase())
            {
                return false;
            }
        }
        true
    }
}

/// A captured error or panic, kept separately from plain log lines so
/// a panel can show it prominently with its location/backtrace.
///
/// This crate does not install a panic hook; the app (or the runtime's
/// own panic handling) forwards what it caught via
/// [`EventLog::record_error`].
#[derive(Clone, Debug, PartialEq)]
pub struct ErrorRecord {
    /// Error/panic message.
    pub message: String,
    /// Where it happened, e.g. `src/app.rs:42:9`, if known.
    pub location: Option<String>,
    /// Backtrace text, if captured.
    pub backtrace: Option<String>,
    /// Injected timestamp in milliseconds.
    pub at_ms: f64,
}

impl ErrorRecord {
    /// An error with just a message and timestamp.
    pub fn new(message: impl Into<String>, at_ms: f64) -> Self {
        Self {
            message: message.into(),
            location: None,
            backtrace: None,
            at_ms: clean_ms(at_ms),
        }
    }

    /// Attach a source location.
    pub fn with_location(mut self, location: impl Into<String>) -> Self {
        self.location = Some(location.into());
        self
    }

    /// Attach backtrace text.
    pub fn with_backtrace(mut self, backtrace: impl Into<String>) -> Self {
        self.backtrace = Some(backtrace.into());
        self
    }

    /// One-line summary: `boom (at src/app.rs:42:9)`.
    pub fn summary(&self) -> String {
        match &self.location {
            Some(location) => format!("{} (at {location})", self.message),
            None => self.message.clone(),
        }
    }
}

/// Default number of log entries kept before the oldest are dropped.
pub const DEFAULT_LOG_CAPACITY: usize = 500;

/// Bounded ring-buffer event log.
#[derive(Clone, Debug)]
pub struct EventLog {
    entries: VecDeque<LogEntry>,
    errors: VecDeque<ErrorRecord>,
    capacity: usize,
    next_sequence: u64,
    dropped: usize,
}

impl Default for EventLog {
    fn default() -> Self {
        Self::new()
    }
}

impl EventLog {
    /// A log keeping the last [`DEFAULT_LOG_CAPACITY`] entries.
    pub fn new() -> Self {
        Self::with_capacity(DEFAULT_LOG_CAPACITY)
    }

    /// A log keeping the last `capacity` entries (and the same number
    /// of error records). A capacity of `0` records nothing.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            entries: VecDeque::new(),
            errors: VecDeque::new(),
            capacity,
            next_sequence: 1,
            dropped: 0,
        }
    }

    /// Append an entry. Returns its sequence number, or `None` when
    /// the capacity is `0`.
    pub fn log(
        &mut self,
        level: LogLevel,
        category: impl Into<String>,
        message: impl Into<String>,
        at_ms: f64,
    ) -> Option<u64> {
        if self.capacity == 0 {
            self.dropped += 1;
            return None;
        }
        if self.entries.len() == self.capacity {
            self.entries.pop_front();
            self.dropped += 1;
        }
        let sequence = self.next_sequence;
        self.next_sequence += 1;
        self.entries.push_back(LogEntry {
            sequence,
            level,
            category: category.into(),
            message: message.into(),
            at_ms: clean_ms(at_ms),
        });
        Some(sequence)
    }

    /// Log at [`LogLevel::Debug`].
    pub fn debug(
        &mut self,
        category: impl Into<String>,
        message: impl Into<String>,
        at_ms: f64,
    ) -> Option<u64> {
        self.log(LogLevel::Debug, category, message, at_ms)
    }

    /// Log at [`LogLevel::Info`].
    pub fn info(
        &mut self,
        category: impl Into<String>,
        message: impl Into<String>,
        at_ms: f64,
    ) -> Option<u64> {
        self.log(LogLevel::Info, category, message, at_ms)
    }

    /// Log at [`LogLevel::Warn`].
    pub fn warn(
        &mut self,
        category: impl Into<String>,
        message: impl Into<String>,
        at_ms: f64,
    ) -> Option<u64> {
        self.log(LogLevel::Warn, category, message, at_ms)
    }

    /// Log at [`LogLevel::Error`].
    pub fn error(
        &mut self,
        category: impl Into<String>,
        message: impl Into<String>,
        at_ms: f64,
    ) -> Option<u64> {
        self.log(LogLevel::Error, category, message, at_ms)
    }

    /// Record a captured error/panic: kept in
    /// [`EventLog::errors`] and mirrored as an `ERROR` entry in the
    /// `error` category.
    pub fn record_error(&mut self, error: ErrorRecord) {
        let at_ms = error.at_ms;
        let summary = error.summary();
        if self.capacity > 0 {
            if self.errors.len() == self.capacity {
                self.errors.pop_front();
            }
            self.errors.push_back(error);
        }
        self.log(LogLevel::Error, "error", summary, at_ms);
    }

    /// Captured error records, oldest first.
    pub fn errors(&self) -> impl Iterator<Item = &ErrorRecord> {
        self.errors.iter()
    }

    /// Entries currently held, oldest first.
    pub fn entries(&self) -> impl Iterator<Item = &LogEntry> {
        self.entries.iter()
    }

    /// How many entries are held.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether no entries are held.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// How many entries were dropped because the ring was full
    /// (or the capacity is `0`).
    pub fn dropped(&self) -> usize {
        self.dropped
    }

    /// Forget all entries and error records (sequence numbers keep
    /// counting up).
    pub fn clear(&mut self) {
        self.entries.clear();
        self.errors.clear();
        self.dropped = 0;
    }

    /// Entries passing `filter`, oldest first.
    pub fn filter<'a>(&'a self, filter: &LogFilter) -> Vec<&'a LogEntry> {
        self.entries
            .iter()
            .filter(|entry| filter.matches(entry))
            .collect()
    }

    /// Entries at or above `level`.
    pub fn at_least(&self, level: LogLevel) -> Vec<&LogEntry> {
        self.filter(&LogFilter::new().min_level(level))
    }

    /// Entries in exactly this category.
    pub fn by_category(&self, category: &str) -> Vec<&LogEntry> {
        self.filter(&LogFilter::new().category(category))
    }

    /// Entries whose message contains `needle` (case-insensitive).
    pub fn search(&self, needle: &str) -> Vec<&LogEntry> {
        self.filter(&LogFilter::new().contains(needle))
    }

    /// Distinct categories seen, in first-seen order.
    pub fn categories(&self) -> Vec<&str> {
        let mut categories: Vec<&str> = Vec::new();
        for entry in &self.entries {
            if !categories.contains(&entry.category.as_str()) {
                categories.push(entry.category.as_str());
            }
        }
        categories
    }

    /// Entry count per level, in severity order, including zeroes.
    pub fn count_by_level(&self) -> Vec<(LogLevel, usize)> {
        [
            LogLevel::Debug,
            LogLevel::Info,
            LogLevel::Warn,
            LogLevel::Error,
        ]
        .into_iter()
        .map(|level| {
            (
                level,
                self.entries.iter().filter(|e| e.level == level).count(),
            )
        })
        .collect()
    }

    /// Formatted entries passing `filter`, one per line.
    pub fn format_filtered(&self, filter: &LogFilter) -> String {
        let lines: Vec<String> = self
            .filter(filter)
            .into_iter()
            .map(LogEntry::format)
            .collect();
        if lines.is_empty() {
            "(no log entries)".to_string()
        } else {
            lines.join("\n")
        }
    }

    /// All entries formatted, one per line.
    pub fn report_text(&self) -> String {
        self.format_filtered(&LogFilter::new())
    }
}
