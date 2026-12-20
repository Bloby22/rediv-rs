//! The [`Devtools`] session: one object holding the component tree,
//! render profiler, state inspector, event log, performance marks
//! and network log, with text / JSON / HTML-overlay export.
//!
//! Recording through the session's convenience methods honours the
//! enabled flag, so production builds can disable devtools and every
//! `record_*` call becomes a cheap no-op. The sub-collections are
//! also reachable directly (`tree_mut()`, `profiler_mut()`, …) for
//! queries and advanced use; writes through those bypass the flag.

use crate::log::{DEFAULT_LOG_CAPACITY, ErrorRecord, EventLog, LogLevel};
use crate::marks::PerformanceMarks;
use crate::network::{DEFAULT_NETWORK_CAPACITY, NetworkLog, RequestRecord};
use crate::profiler::{DEFAULT_RENDER_CAPACITY, RenderEvent, RenderProfiler, RenderReason};
use crate::snapshot::{Snapshot, format_duration_ms};
use crate::state_inspector::{DEFAULT_STATE_CAPACITY, StateInspector};
use crate::tree::{ComponentId, ComponentInfo, ComponentTree};

/// Capacities and budget for a [`Devtools`] session.
#[derive(Clone, Debug, PartialEq)]
pub struct DevtoolsConfig {
    /// Log entries kept.
    pub log_capacity: usize,
    /// Render events kept.
    pub render_capacity: usize,
    /// State records kept.
    pub state_capacity: usize,
    /// Request records kept.
    pub network_capacity: usize,
    /// Per-render budget in milliseconds, if any.
    pub render_budget_ms: Option<f64>,
}

impl Default for DevtoolsConfig {
    fn default() -> Self {
        Self {
            log_capacity: DEFAULT_LOG_CAPACITY,
            render_capacity: DEFAULT_RENDER_CAPACITY,
            state_capacity: DEFAULT_STATE_CAPACITY,
            network_capacity: DEFAULT_NETWORK_CAPACITY,
            render_budget_ms: None,
        }
    }
}

/// Headline numbers for a session, for badges/headers.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SessionSummary {
    /// Whether recording is enabled.
    pub enabled: bool,
    /// Registered components.
    pub components: usize,
    /// Structural tree warnings.
    pub tree_warnings: usize,
    /// Recorded renders (held).
    pub renders: usize,
    /// Total held render time in milliseconds.
    pub render_total_ms: f64,
    /// Renders over the configured budget.
    pub budget_warnings: usize,
    /// State records held.
    pub state_records: usize,
    /// Log entries held.
    pub log_entries: usize,
    /// Log entries at `WARN` or above.
    pub warnings_and_errors: usize,
    /// Captured error records.
    pub errors: usize,
    /// Requests held.
    pub requests: usize,
    /// Failed requests held.
    pub failed_requests: usize,
    /// Performance marks held.
    pub marks: usize,
    /// Performance measures held.
    pub measures: usize,
}

/// One devtools session: all collectors plus the enabled flag.
///
/// An explicitly constructed session starts enabled. (The
/// thread-local global in [`crate::global`] starts enabled only in
/// debug builds.)
#[derive(Clone, Debug)]
pub struct Devtools {
    enabled: bool,
    tree: ComponentTree,
    profiler: RenderProfiler,
    state: StateInspector,
    log: EventLog,
    marks: PerformanceMarks,
    network: NetworkLog,
}

impl Default for Devtools {
    fn default() -> Self {
        Self::new()
    }
}

impl Devtools {
    /// A session with default capacities, enabled.
    pub fn new() -> Self {
        Self::with_config(DevtoolsConfig::default())
    }

    /// A session with the given capacities/budget, enabled.
    pub fn with_config(config: DevtoolsConfig) -> Self {
        let mut profiler = RenderProfiler::with_capacity(config.render_capacity);
        profiler.set_budget_ms(config.render_budget_ms);
        Self {
            enabled: true,
            tree: ComponentTree::new(),
            profiler,
            state: StateInspector::with_capacity(config.state_capacity),
            log: EventLog::with_capacity(config.log_capacity),
            marks: PerformanceMarks::new(),
            network: NetworkLog::with_capacity(config.network_capacity),
        }
    }

    /// Whether recording through the convenience methods is enabled.
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Enable recording.
    pub fn enable(&mut self) {
        self.enabled = true;
    }

    /// Disable recording: every `record_*` / `register_*` / `log`
    /// convenience call becomes a no-op returning `false`/`None`.
    /// Already-recorded data is kept and stays queryable/exportable.
    pub fn disable(&mut self) {
        self.enabled = false;
    }

    /// Set the enabled flag.
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Forget everything recorded (the enabled flag is kept).
    pub fn reset(&mut self) {
        self.tree.clear();
        self.profiler.reset();
        self.state.clear();
        self.log.clear();
        self.marks.clear();
        self.network.clear();
    }

    // --- Direct access to the collectors ---

    /// The component tree registry.
    pub fn tree(&self) -> &ComponentTree {
        &self.tree
    }

    /// Mutable component tree registry (bypasses the enabled flag).
    pub fn tree_mut(&mut self) -> &mut ComponentTree {
        &mut self.tree
    }

    /// The render profiler.
    pub fn profiler(&self) -> &RenderProfiler {
        &self.profiler
    }

    /// Mutable render profiler (bypasses the enabled flag).
    pub fn profiler_mut(&mut self) -> &mut RenderProfiler {
        &mut self.profiler
    }

    /// The state inspector.
    pub fn state(&self) -> &StateInspector {
        &self.state
    }

    /// Mutable state inspector (bypasses the enabled flag).
    pub fn state_mut(&mut self) -> &mut StateInspector {
        &mut self.state
    }

    /// The event log.
    pub fn log(&self) -> &EventLog {
        &self.log
    }

    /// Mutable event log (bypasses the enabled flag).
    pub fn log_mut(&mut self) -> &mut EventLog {
        &mut self.log
    }

    /// Performance marks/measures.
    pub fn marks(&self) -> &PerformanceMarks {
        &self.marks
    }

    /// Mutable performance marks (bypasses the enabled flag).
    pub fn marks_mut(&mut self) -> &mut PerformanceMarks {
        &mut self.marks
    }

    /// The network log.
    pub fn network(&self) -> &NetworkLog {
        &self.network
    }

    /// Mutable network log (bypasses the enabled flag).
    pub fn network_mut(&mut self) -> &mut NetworkLog {
        &mut self.network
    }

    // --- Gated recording conveniences ---

    /// Register a mounted component. `false` when disabled or the id
    /// is already registered.
    pub fn register_component(&mut self, info: ComponentInfo) -> bool {
        self.enabled && self.tree.register(info)
    }

    /// Unregister a component subtree; returns records removed
    /// (`0` when disabled or unknown).
    pub fn unregister_component(&mut self, id: ComponentId) -> usize {
        if self.enabled {
            self.tree.unregister(id)
        } else {
            0
        }
    }

    /// Record a render event; returns its duration, or `None` when
    /// disabled.
    pub fn record_render_event(&mut self, event: RenderEvent) -> Option<f64> {
        if self.enabled {
            Some(self.profiler.record(event))
        } else {
            None
        }
    }

    /// Record a render by name and injected start/end timestamps.
    pub fn record_render(
        &mut self,
        name: impl Into<String>,
        start_ms: f64,
        end_ms: f64,
        reason: RenderReason,
    ) -> Option<f64> {
        self.record_render_event(RenderEvent::new(name, start_ms, end_ms, reason))
    }

    /// Record a state snapshot; returns its sequence number, or
    /// `None` when disabled.
    pub fn record_state(
        &mut self,
        name: impl Into<String>,
        snapshot: Snapshot,
        at_ms: f64,
    ) -> Option<u64> {
        if self.enabled {
            self.state.record(name, snapshot, at_ms)
        } else {
            None
        }
    }

    /// Append a log entry; returns its sequence number, or `None`
    /// when disabled.
    pub fn log_entry(
        &mut self,
        level: LogLevel,
        category: impl Into<String>,
        message: impl Into<String>,
        at_ms: f64,
    ) -> Option<u64> {
        if self.enabled {
            self.log.log(level, category, message, at_ms)
        } else {
            None
        }
    }

    /// Record a captured error/panic. No-op when disabled.
    pub fn record_error(&mut self, error: ErrorRecord) {
        if self.enabled {
            self.log.record_error(error);
        }
    }

    /// Place a performance mark. `false` when disabled.
    pub fn mark(&mut self, name: impl Into<String>, at_ms: f64) -> bool {
        if self.enabled {
            self.marks.mark(name, at_ms);
            true
        } else {
            false
        }
    }

    /// Measure between two marks and store it. Returns the duration,
    /// or `None` when disabled or a mark is missing.
    pub fn measure(
        &mut self,
        name: impl Into<String>,
        start_mark: &str,
        end_mark: &str,
    ) -> Option<f64> {
        if !self.enabled {
            return None;
        }
        self.marks
            .measure(name, start_mark, end_mark)
            .map(|measure| measure.duration_ms())
    }

    /// Record a finished request. `false` when disabled.
    pub fn record_request(&mut self, record: RequestRecord) -> bool {
        self.enabled && self.network.record(record)
    }

    /// Headline numbers for this session.
    pub fn summary(&self) -> SessionSummary {
        SessionSummary {
            enabled: self.enabled,
            components: self.tree.len(),
            tree_warnings: self.tree.warnings().len(),
            renders: self.profiler.total_renders(),
            render_total_ms: self.profiler.total_time_ms(),
            budget_warnings: self.profiler.budget_warnings().len(),
            state_records: self.state.len(),
            log_entries: self.log.len(),
            warnings_and_errors: self.log.at_least(LogLevel::Warn).len(),
            errors: self.log.errors().count(),
            requests: self.network.len(),
            failed_requests: self.network.failed().len(),
            marks: self.marks.marks().len(),
            measures: self.marks.measures().len(),
        }
    }

    /// The whole session as a plain-text report with a section per
    /// collector — suitable for a console dump or a bug report.
    pub fn report_text(&self) -> String {
        let summary = self.summary();
        let mut out = String::new();
        out.push_str(&format!(
            "rediv-devtools session (enabled: {}, {} components, {} renders / {}, {} log entries, {} requests)\n",
            summary.enabled,
            summary.components,
            summary.renders,
            format_duration_ms(summary.render_total_ms),
            summary.log_entries,
            summary.requests,
        ));

        out.push_str("\n== Component tree ==\n");
        out.push_str(&self.tree.pretty_print());
        out.push('\n');
        for warning in self.tree.warnings() {
            out.push_str(&format!("warning: {warning}\n"));
        }

        out.push_str("\n== Renders ==\n");
        out.push_str(&self.profiler.report_text());
        out.push('\n');
        for warning in self.profiler.budget_warnings() {
            out.push_str(&format!("budget: {warning}\n"));
        }
        out.push_str("\n-- flamegraph --\n");
        out.push_str(&self.profiler.flamegraph_text());
        out.push('\n');

        out.push_str("\n== State ==\n");
        out.push_str(&self.state.report_text());
        out.push('\n');

        out.push_str("\n== Log ==\n");
        out.push_str(&self.log.report_text());
        out.push('\n');

        out.push_str("\n== Marks & measures ==\n");
        out.push_str(&self.marks.report_text());
        out.push('\n');

        out.push_str("\n== Network ==\n");
        out.push_str(&self.network.report_text());
        out.push('\n');
        out
    }

    /// The whole session as a JSON string (hand-rolled, no serde
    /// dependency). Numbers that are not finite are emitted as `0`.
    pub fn report_json(&self) -> String {
        let summary = self.summary();
        let mut out = String::from("{");
        out.push_str(&format!(
            "\"enabled\":{},\"summary\":{{\"components\":{},\"tree_warnings\":{},\"renders\":{},\"render_total_ms\":{},\"budget_warnings\":{},\"state_records\":{},\"log_entries\":{},\"warnings_and_errors\":{},\"errors\":{},\"requests\":{},\"failed_requests\":{},\"marks\":{},\"measures\":{}}}",
            summary.enabled,
            summary.components,
            summary.tree_warnings,
            summary.renders,
            json_number(summary.render_total_ms),
            summary.budget_warnings,
            summary.state_records,
            summary.log_entries,
            summary.warnings_and_errors,
            summary.errors,
            summary.requests,
            summary.failed_requests,
            summary.marks,
            summary.measures,
        ));

        out.push_str(",\"components\":[");
        for (index, info) in self.tree.traversal().into_iter().enumerate() {
            if index > 0 {
                out.push(',');
            }
            out.push_str(&format!(
                "{{\"id\":{},\"name\":{},\"parent\":{},\"key\":{},\"in_list\":{},\"props\":{},\"state\":{}}}",
                info.id.0,
                json_string(&info.name),
                info.parent.map_or_else(|| "null".to_string(), |id| id.0.to_string()),
                info.key
                    .as_deref()
                    .map_or_else(|| "null".to_string(), json_string),
                info.in_list,
                snapshot_json(&info.props),
                snapshot_json(&info.state),
            ));
        }
        out.push(']');

        out.push_str(",\"tree_warnings\":[");
        for (index, warning) in self.tree.warnings().iter().enumerate() {
            if index > 0 {
                out.push(',');
            }
            out.push_str(&json_string(&warning.to_string()));
        }
        out.push(']');

        out.push_str(",\"renders\":[");
        for (index, event) in self.profiler.events().enumerate() {
            if index > 0 {
                out.push(',');
            }
            out.push_str(&format!(
                "{{\"name\":{},\"component_id\":{},\"start_ms\":{},\"end_ms\":{},\"duration_ms\":{},\"reason\":{},\"depth\":{}}}",
                json_string(&event.name),
                event
                    .component_id
                    .map_or_else(|| "null".to_string(), |id| id.0.to_string()),
                json_number(event.start_ms),
                json_number(event.end_ms),
                json_number(event.duration_ms()),
                json_string(event.reason.as_str()),
                event.depth,
            ));
        }
        out.push(']');

        out.push_str(",\"render_stats\":[");
        for (index, stats) in self.profiler.all_stats().iter().enumerate() {
            if index > 0 {
                out.push(',');
            }
            out.push_str(&format!(
                "{{\"name\":{},\"count\":{},\"total_ms\":{},\"avg_ms\":{},\"max_ms\":{},\"min_ms\":{},\"last_ms\":{},\"mounts\":{},\"updates\":{}}}",
                json_string(&stats.name),
                stats.count,
                json_number(stats.total_ms),
                json_number(stats.avg_ms()),
                json_number(stats.max_ms),
                json_number(stats.min_ms),
                json_number(stats.last_ms),
                stats.mounts,
                stats.updates,
            ));
        }
        out.push(']');

        out.push_str(",\"state\":[");
        for (index, record) in self.state.history().enumerate() {
            if index > 0 {
                out.push(',');
            }
            out.push_str(&format!(
                "{{\"sequence\":{},\"name\":{},\"label\":{},\"at_ms\":{},\"snapshot\":{}}}",
                record.sequence,
                json_string(&record.name),
                record
                    .label
                    .as_deref()
                    .map_or_else(|| "null".to_string(), json_string),
                json_number(record.at_ms),
                snapshot_json(&record.snapshot),
            ));
        }
        out.push(']');

        out.push_str(",\"log\":[");
        for (index, entry) in self.log.entries().enumerate() {
            if index > 0 {
                out.push(',');
            }
            out.push_str(&format!(
                "{{\"sequence\":{},\"level\":{},\"category\":{},\"message\":{},\"at_ms\":{}}}",
                entry.sequence,
                json_string(entry.level.as_str()),
                json_string(&entry.category),
                json_string(&entry.message),
                json_number(entry.at_ms),
            ));
        }
        out.push(']');

        out.push_str(",\"errors\":[");
        for (index, error) in self.log.errors().enumerate() {
            if index > 0 {
                out.push(',');
            }
            out.push_str(&format!(
                "{{\"message\":{},\"location\":{},\"at_ms\":{}}}",
                json_string(&error.message),
                error
                    .location
                    .as_deref()
                    .map_or_else(|| "null".to_string(), json_string),
                json_number(error.at_ms),
            ));
        }
        out.push(']');

        out.push_str(",\"marks\":[");
        for (index, mark) in self.marks.marks().iter().enumerate() {
            if index > 0 {
                out.push(',');
            }
            out.push_str(&format!(
                "{{\"name\":{},\"at_ms\":{}}}",
                json_string(&mark.name),
                json_number(mark.at_ms),
            ));
        }
        out.push(']');

        out.push_str(",\"measures\":[");
        for (index, measure) in self.marks.measures().iter().enumerate() {
            if index > 0 {
                out.push(',');
            }
            out.push_str(&format!(
                "{{\"name\":{},\"start_ms\":{},\"end_ms\":{},\"duration_ms\":{}}}",
                json_string(&measure.name),
                json_number(measure.start_ms),
                json_number(measure.end_ms),
                json_number(measure.duration_ms()),
            ));
        }
        out.push(']');

        out.push_str(",\"network\":[");
        for (index, record) in self.network.records().enumerate() {
            if index > 0 {
                out.push(',');
            }
            out.push_str(&format!(
                "{{\"method\":{},\"url\":{},\"status\":{},\"started_at_ms\":{},\"duration_ms\":{},\"error\":{},\"response_bytes\":{}}}",
                json_string(&record.method),
                json_string(&record.url),
                record
                    .status
                    .map_or_else(|| "null".to_string(), |status| status.to_string()),
                json_number(record.started_at_ms),
                json_number(record.duration_ms),
                record
                    .error
                    .as_deref()
                    .map_or_else(|| "null".to_string(), json_string),
                record
                    .response_bytes
                    .map_or_else(|| "null".to_string(), |bytes| bytes.to_string()),
            ));
        }
        out.push_str("]}");
        out
    }

    /// A self-contained HTML overlay panel (`<style>` + markup, no
    /// scripts, no external assets) showing the tree, profiler, log,
    /// state and network sections. Inject it into the page (the wasm
    /// bridge's `overlay_node` does this via `inner_html`) or save it
    /// as a standalone fragment. All recorded text is HTML-escaped.
    pub fn overlay_html(&self) -> String {
        let summary = self.summary();
        let mut out = String::new();
        out.push_str(OVERLAY_CSS);
        out.push_str(
            "<div class=\"rediv-devtools\" role=\"complementary\" aria-label=\"Rediv devtools\">",
        );
        out.push_str(&format!(
            "<div class=\"rediv-devtools-header\">rediv-devtools \
             <span>{} components · {} renders ({}) · {} log · {} requests{}</span></div>",
            summary.components,
            summary.renders,
            html_escape(&format_duration_ms(summary.render_total_ms)),
            summary.log_entries,
            summary.requests,
            if summary.enabled { "" } else { " · disabled" },
        ));
        for (title, body) in [
            ("Component tree", self.tree.pretty_print()),
            ("Renders", self.profiler.report_text()),
            ("Flamegraph", self.profiler.flamegraph_text()),
            ("State", self.state.report_text()),
            ("Log", self.log.report_text()),
            ("Marks & measures", self.marks.report_text()),
            ("Network", self.network.report_text()),
        ] {
            out.push_str(&format!(
                "<details open><summary>{}</summary><pre>{}</pre></details>",
                html_escape(title),
                html_escape(&body),
            ));
        }
        let warnings: Vec<String> = self
            .tree
            .warnings()
            .iter()
            .map(ToString::to_string)
            .chain(
                self.profiler
                    .budget_warnings()
                    .iter()
                    .map(ToString::to_string),
            )
            .collect();
        if !warnings.is_empty() {
            out.push_str(&format!(
                "<details open><summary>Warnings ({})</summary><pre>{}</pre></details>",
                warnings.len(),
                html_escape(&warnings.join("\n")),
            ));
        }
        out.push_str("</div>");
        out
    }
}

const OVERLAY_CSS: &str = "<style>\
.rediv-devtools{position:fixed;right:12px;bottom:12px;z-index:2147483647;\
max-width:min(560px,92vw);max-height:70vh;overflow:auto;\
background:#111827;color:#e5e7eb;border:1px solid #374151;border-radius:10px;\
font:12px/1.5 ui-monospace,SFMono-Regular,Menlo,monospace;padding:10px 12px;\
box-shadow:0 12px 32px rgba(0,0,0,.45)}\
.rediv-devtools-header{font-weight:700;margin-bottom:6px}\
.rediv-devtools-header span{font-weight:400;color:#9ca3af}\
.rediv-devtools summary{cursor:pointer;color:#93c5fd;margin-top:6px}\
.rediv-devtools pre{margin:4px 0 8px;white-space:pre-wrap;word-break:break-word}\
</style>";

fn snapshot_json(snapshot: &Snapshot) -> String {
    let mut out = String::from("{");
    for (index, (key, value)) in snapshot.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str(&json_string(key));
        out.push(':');
        out.push_str(&json_string(value));
    }
    out.push('}');
    out
}

fn json_number(value: f64) -> String {
    if value.is_finite() {
        // Keep integers tidy (`12` not `12.0` is not required by JSON,
        // but stable output is nicer to diff).
        if value == value.trunc() && value.abs() < 1e15 {
            format!("{}", value as i64)
        } else {
            format!("{value}")
        }
    } else {
        "0".to_string()
    }
}

/// Escape a string for inclusion inside a JSON string literal
/// (without the surrounding quotes): quotes, backslashes and control
/// characters are escaped; other Unicode passes through as UTF-8.
pub fn json_escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            ch if (ch as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", ch as u32));
            }
            ch => out.push(ch),
        }
    }
    out
}

/// A complete JSON string literal, quotes included.
pub fn json_string(value: &str) -> String {
    format!("\"{}\"", json_escape(value))
}

/// Escape text for HTML content/attribute contexts
/// (`& < > " '`).
pub fn html_escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            ch => out.push(ch),
        }
    }
    out
}
