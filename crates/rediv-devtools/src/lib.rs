//! Developer tools for Rediv, in pure Rust with no dependencies.
//!
//! This is an **in-app instrumentation library**, not a browser
//! extension: nothing is injected into a page automatically and no
//! render loop is hooked. The app (or a thin wrapper around its
//! components) reports what happens — mounts, renders, state
//! changes, actions, requests — and this crate records, aggregates
//! and renders it back as text, JSON or an HTML overlay panel.
//!
//! What is inside:
//!
//! - [`ComponentTree`] — registry of mounted components with props /
//!   state [`Snapshot`]s, traversal, search, pretty-printing and
//!   structural warnings (duplicate sibling keys, list items without
//!   keys, orphan parents, cycles).
//! - [`RenderProfiler`] — render events with reasons
//!   (mount/update/parent/props/state/…), per-component aggregates,
//!   slowest rankings, budget warnings and a flamegraph-style text
//!   report.
//! - [`StateInspector`] — named state snapshots with bounded
//!   history, diffs between snapshots and a time-travel cursor
//!   (inspection only; it never writes state back into the app).
//! - [`EventLog`] — bounded ring-buffer log with levels, categories,
//!   filtering, and structured [`ErrorRecord`]s for captured
//!   errors/panics.
//! - [`PerformanceMarks`] — `performance.mark`-style marks and
//!   measures between them.
//! - [`NetworkLog`] — request records (method, URL, status,
//!   duration, sizes) with summary statistics. Records only: this
//!   crate performs and intercepts no networking.
//! - [`Devtools`] — one session holding all of the above, with an
//!   enable/disable flag for production and text / JSON /
//!   HTML-overlay export. [`global`] is a thread-local session for
//!   sprinkle-anywhere instrumentation; it starts enabled in debug
//!   builds and disabled in release builds.
//!
//! Every timestamp is **injected** by the caller in milliseconds
//! (e.g. `performance.now()` in the browser, a fake clock in tests);
//! the core never reads a clock, so it behaves identically on native
//! and wasm and is fully testable natively.
//!
//! On wasm32 with the default `rediv` feature, the bridge converts
//! runtime `Node` trees into inspectable [`NodeSnapshot`]s /
//! [`ComponentTree`]s (`inspect_node`, `component_tree_from_node`),
//! mirrors reports to the browser console (`console_report`), and
//! builds an overlay node (`overlay_node`) the app can render next
//! to its UI.
//!
//! ```rust
//! use rediv_devtools::{
//!     ComponentId, ComponentInfo, Devtools, LogLevel, RenderReason, Snapshot,
//! };
//!
//! let mut devtools = Devtools::new();
//! devtools.register_component(ComponentInfo::new(1, "App", None));
//! devtools.register_component(
//!     ComponentInfo::new(2, "Counter", Some(ComponentId(1)))
//!         .with_state(Snapshot::from_pairs([("count", "0")])),
//! );
//!
//! devtools.record_render("Counter", 10.0, 12.5, RenderReason::Mount);
//! devtools.record_render("Counter", 100.0, 101.0, RenderReason::State);
//! devtools.record_state(
//!     "counter",
//!     Snapshot::from_pairs([("count", "1")]),
//!     101.0,
//! );
//! devtools.log_entry(LogLevel::Info, "action", "increment", 101.0);
//!
//! let stats = devtools.profiler().stats_for("Counter").unwrap();
//! assert_eq!(stats.count, 2);
//! assert_eq!(stats.total_ms, 3.5);
//! assert!(devtools.tree().pretty_print().contains("Counter (#2)"));
//! assert!(devtools.report_json().contains("\"Counter\""));
//!
//! // Production: recording becomes a no-op, data stays readable.
//! devtools.disable();
//! assert_eq!(
//!     devtools.record_render("Counter", 200.0, 201.0, RenderReason::State),
//!     None,
//! );
//! ```

pub mod global;
pub mod log;
pub mod marks;
pub mod network;
pub mod profiler;
pub mod report;
pub mod snapshot;
pub mod state_inspector;
pub mod tree;

pub use log::{DEFAULT_LOG_CAPACITY, ErrorRecord, EventLog, LogEntry, LogFilter, LogLevel};
pub use marks::{Mark, Measure, PerformanceMarks};
pub use network::{DEFAULT_NETWORK_CAPACITY, NetworkLog, NetworkSummary, RequestRecord};
pub use profiler::{
    BudgetWarning, ComponentStats, DEFAULT_RENDER_CAPACITY, RenderEvent, RenderProfiler,
    RenderReason,
};
pub use report::{Devtools, DevtoolsConfig, SessionSummary, html_escape, json_escape, json_string};
pub use snapshot::{ChangedValue, Snapshot, SnapshotDiff, diff_snapshots, format_duration_ms};
pub use state_inspector::{DEFAULT_STATE_CAPACITY, StateInspector, StateRecord};
pub use tree::{ComponentId, ComponentInfo, ComponentTree, NodeSnapshot, TreeWarning};

#[cfg(all(feature = "rediv", target_arch = "wasm32"))]
mod bridge;

#[cfg(all(feature = "rediv", target_arch = "wasm32"))]
pub use bridge::{
    component_tree_from_node, console_global_report, console_report, global_overlay_node,
    inspect_node, log_entry_to_console, overlay_node, summary_badge_node,
};
