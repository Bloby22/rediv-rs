//! Thread-local global session, so instrumentation calls can be
//! sprinkled through components without threading a [`Devtools`]
//! handle everywhere.
//!
//! The global session starts **enabled in debug builds and disabled
//! in release builds** (`cfg!(debug_assertions)`), so production
//! builds pay only a flag check per call unless the app explicitly
//! calls [`enable`]. Even when enabled, recording is bounded (ring
//! buffers with fixed capacities) and allocates only the strings the
//! caller hands in — but formatting snapshots/props at call sites
//! still costs whatever the caller spends formatting them, so guard
//! expensive snapshot building with [`is_enabled`] when it matters.
//!
//! Single-threaded like the Rediv runtime: each thread gets its own
//! session.

use std::cell::RefCell;

use crate::log::{ErrorRecord, LogLevel};
use crate::network::RequestRecord;
use crate::profiler::{RenderEvent, RenderReason};
use crate::report::Devtools;
use crate::snapshot::Snapshot;
use crate::tree::{ComponentId, ComponentInfo};

thread_local! {
    static SESSION: RefCell<Devtools> = RefCell::new({
        let mut session = Devtools::new();
        session.set_enabled(cfg!(debug_assertions));
        session
    });
}

/// Run `f` with a shared reference to the global session.
pub fn with<R>(f: impl FnOnce(&Devtools) -> R) -> R {
    SESSION.with(|session| f(&session.borrow()))
}

/// Run `f` with a mutable reference to the global session. Do not
/// call other `global::` functions from inside `f` (the session is
/// already borrowed).
pub fn with_mut<R>(f: impl FnOnce(&mut Devtools) -> R) -> R {
    SESSION.with(|session| f(&mut session.borrow_mut()))
}

/// Whether the global session is recording.
pub fn is_enabled() -> bool {
    with(Devtools::is_enabled)
}

/// Enable recording on the global session.
pub fn enable() {
    with_mut(Devtools::enable);
}

/// Disable recording on the global session (recorded data is kept).
pub fn disable() {
    with_mut(Devtools::disable);
}

/// Forget everything recorded in the global session.
pub fn reset() {
    with_mut(Devtools::reset);
}

/// Register a mounted component in the global session.
pub fn register_component(info: ComponentInfo) -> bool {
    with_mut(|session| session.register_component(info))
}

/// Unregister a component subtree from the global session.
pub fn unregister_component(id: ComponentId) -> usize {
    with_mut(|session| session.unregister_component(id))
}

/// Record a render event in the global session.
pub fn record_render_event(event: RenderEvent) -> Option<f64> {
    with_mut(|session| session.record_render_event(event))
}

/// Record a render by name and injected timestamps.
pub fn record_render(
    name: impl Into<String>,
    start_ms: f64,
    end_ms: f64,
    reason: RenderReason,
) -> Option<f64> {
    with_mut(|session| session.record_render(name, start_ms, end_ms, reason))
}

/// Record a state snapshot in the global session.
pub fn record_state(name: impl Into<String>, snapshot: Snapshot, at_ms: f64) -> Option<u64> {
    with_mut(|session| session.record_state(name, snapshot, at_ms))
}

/// Append a log entry to the global session.
pub fn log(
    level: LogLevel,
    category: impl Into<String>,
    message: impl Into<String>,
    at_ms: f64,
) -> Option<u64> {
    with_mut(|session| session.log_entry(level, category, message, at_ms))
}

/// Log at debug level in the global session.
pub fn debug(category: impl Into<String>, message: impl Into<String>, at_ms: f64) -> Option<u64> {
    log(LogLevel::Debug, category, message, at_ms)
}

/// Log at info level in the global session.
pub fn info(category: impl Into<String>, message: impl Into<String>, at_ms: f64) -> Option<u64> {
    log(LogLevel::Info, category, message, at_ms)
}

/// Log at warn level in the global session.
pub fn warn(category: impl Into<String>, message: impl Into<String>, at_ms: f64) -> Option<u64> {
    log(LogLevel::Warn, category, message, at_ms)
}

/// Log at error level in the global session.
pub fn error(category: impl Into<String>, message: impl Into<String>, at_ms: f64) -> Option<u64> {
    log(LogLevel::Error, category, message, at_ms)
}

/// Record a captured error/panic in the global session.
pub fn record_error(error: ErrorRecord) {
    with_mut(|session| session.record_error(error));
}

/// Place a performance mark in the global session.
pub fn mark(name: impl Into<String>, at_ms: f64) -> bool {
    with_mut(|session| session.mark(name, at_ms))
}

/// Measure between two marks in the global session.
pub fn measure(name: impl Into<String>, start_mark: &str, end_mark: &str) -> Option<f64> {
    with_mut(|session| session.measure(name, start_mark, end_mark))
}

/// Record a finished request in the global session.
pub fn record_request(record: RequestRecord) -> bool {
    with_mut(|session| session.record_request(record))
}

/// Plain-text report of the global session.
pub fn report_text() -> String {
    with(Devtools::report_text)
}

/// JSON report of the global session.
pub fn report_json() -> String {
    with(Devtools::report_json)
}

/// HTML overlay panel for the global session.
pub fn overlay_html() -> String {
    with(Devtools::overlay_html)
}
