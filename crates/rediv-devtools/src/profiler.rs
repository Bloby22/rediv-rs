//! Render profiling: how often each component renders, how long it
//! takes, why, and which renders blew the frame budget.
//!
//! Timestamps are injected milliseconds (e.g. `performance.now()` in
//! the browser, a fake clock in tests); the profiler never reads a
//! clock itself, so it behaves identically on native and wasm.

use std::collections::VecDeque;
use std::fmt;

use crate::snapshot::{clean_ms, duration_ms, format_duration_ms};
use crate::tree::ComponentId;

/// Why a component rendered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RenderReason {
    /// First render after mounting.
    Mount,
    /// Re-render for an unspecified reason.
    #[default]
    Update,
    /// The parent re-rendered and took this component with it.
    Parent,
    /// Props changed.
    Props,
    /// Local state changed.
    State,
    /// A consumed context value changed.
    Context,
    /// Explicitly forced (e.g. a manual refresh).
    Manual,
}

impl RenderReason {
    /// Short label used in reports: `mount`, `update`, `parent`,
    /// `props`, `state`, `context`, `manual`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Mount => "mount",
            Self::Update => "update",
            Self::Parent => "parent",
            Self::Props => "props",
            Self::State => "state",
            Self::Context => "context",
            Self::Manual => "manual",
        }
    }
}

impl fmt::Display for RenderReason {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// One recorded render.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderEvent {
    /// Component id, when known.
    pub component_id: Option<ComponentId>,
    /// Component display name.
    pub name: String,
    /// Injected start timestamp in milliseconds.
    pub start_ms: f64,
    /// Injected end timestamp in milliseconds.
    pub end_ms: f64,
    /// Why it rendered.
    pub reason: RenderReason,
    /// Nesting depth in the tree, used by the flamegraph-style report.
    pub depth: usize,
}

impl RenderEvent {
    /// A render of `name` from `start_ms` to `end_ms`.
    pub fn new(name: impl Into<String>, start_ms: f64, end_ms: f64, reason: RenderReason) -> Self {
        Self {
            component_id: None,
            name: name.into(),
            start_ms: clean_ms(start_ms),
            end_ms: clean_ms(end_ms),
            reason,
            depth: 0,
        }
    }

    /// Attach the component id.
    pub fn with_id(mut self, id: ComponentId) -> Self {
        self.component_id = Some(id);
        self
    }

    /// Set the tree depth (for the flamegraph-style report).
    pub fn with_depth(mut self, depth: usize) -> Self {
        self.depth = depth;
        self
    }

    /// How long the render took; backwards intervals clamp to `0`.
    pub fn duration_ms(&self) -> f64 {
        duration_ms(self.start_ms, self.end_ms)
    }
}

/// Aggregated render statistics for one component name.
#[derive(Clone, Debug, PartialEq)]
pub struct ComponentStats {
    /// Component display name.
    pub name: String,
    /// How many renders were recorded.
    pub count: usize,
    /// Sum of render durations, in milliseconds.
    pub total_ms: f64,
    /// Slowest single render, in milliseconds.
    pub max_ms: f64,
    /// Fastest single render, in milliseconds.
    pub min_ms: f64,
    /// Duration of the most recent render, in milliseconds.
    pub last_ms: f64,
    /// Start timestamp of the most recent render.
    pub last_render_at_ms: f64,
    /// Renders with reason [`RenderReason::Mount`].
    pub mounts: usize,
    /// Renders for any other reason.
    pub updates: usize,
}

impl ComponentStats {
    /// Mean render duration in milliseconds (`0` with no renders).
    pub fn avg_ms(&self) -> f64 {
        if self.count == 0 {
            0.0
        } else {
            self.total_ms / self.count as f64
        }
    }
}

/// A render that exceeded the configured budget.
#[derive(Clone, Debug, PartialEq)]
pub struct BudgetWarning {
    /// The offending render.
    pub event: RenderEvent,
    /// The budget it exceeded, in milliseconds.
    pub budget_ms: f64,
}

impl BudgetWarning {
    /// By how much the render exceeded the budget, in milliseconds.
    pub fn over_by_ms(&self) -> f64 {
        (self.event.duration_ms() - self.budget_ms).max(0.0)
    }
}

impl fmt::Display for BudgetWarning {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{} rendered in {} (budget {}, over by {}, reason: {})",
            self.event.name,
            format_duration_ms(self.event.duration_ms()),
            format_duration_ms(self.budget_ms),
            format_duration_ms(self.over_by_ms()),
            self.event.reason,
        )
    }
}

/// Default number of render events kept before the oldest are dropped.
pub const DEFAULT_RENDER_CAPACITY: usize = 1000;

/// Records render events and aggregates them per component.
///
/// Storage is a bounded ring: once `capacity` events are held, each new
/// event drops the oldest (counted in [`RenderProfiler::dropped`]).
/// Aggregates always describe the events currently held, so a long
/// session shows recent behaviour instead of growing without bound.
#[derive(Clone, Debug)]
pub struct RenderProfiler {
    events: VecDeque<RenderEvent>,
    capacity: usize,
    budget_ms: Option<f64>,
    dropped: usize,
}

impl Default for RenderProfiler {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderProfiler {
    /// A profiler keeping the last [`DEFAULT_RENDER_CAPACITY`] events,
    /// with no render budget.
    pub fn new() -> Self {
        Self::with_capacity(DEFAULT_RENDER_CAPACITY)
    }

    /// A profiler keeping the last `capacity` events. A capacity of
    /// `0` records nothing (every event counts as dropped).
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            events: VecDeque::new(),
            capacity,
            budget_ms: None,
            dropped: 0,
        }
    }

    /// Set (or clear, with `None`) the per-render budget in
    /// milliseconds used by [`RenderProfiler::budget_warnings`].
    /// A frame at 60 fps is about `16.7` ms for everything, so a
    /// per-component budget is usually much smaller.
    pub fn set_budget_ms(&mut self, budget_ms: Option<f64>) {
        self.budget_ms = budget_ms.map(clean_ms);
    }

    /// The configured budget, if any.
    pub fn budget_ms(&self) -> Option<f64> {
        self.budget_ms
    }

    /// Record one render event; returns its duration in milliseconds.
    pub fn record(&mut self, event: RenderEvent) -> f64 {
        let duration = event.duration_ms();
        if self.capacity == 0 {
            self.dropped += 1;
            return duration;
        }
        if self.events.len() == self.capacity {
            self.events.pop_front();
            self.dropped += 1;
        }
        self.events.push_back(event);
        duration
    }

    /// Convenience form of [`RenderProfiler::record`].
    pub fn record_render(
        &mut self,
        name: impl Into<String>,
        start_ms: f64,
        end_ms: f64,
        reason: RenderReason,
    ) -> f64 {
        self.record(RenderEvent::new(name, start_ms, end_ms, reason))
    }

    /// Events currently held, oldest first.
    pub fn events(&self) -> impl Iterator<Item = &RenderEvent> {
        self.events.iter()
    }

    /// How many events are currently held.
    pub fn len(&self) -> usize {
        self.events.len()
    }

    /// Whether no events are held.
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    /// How many events were dropped because the ring was full.
    pub fn dropped(&self) -> usize {
        self.dropped
    }

    /// Forget every event (the budget and capacity are kept).
    pub fn reset(&mut self) {
        self.events.clear();
        self.dropped = 0;
    }

    /// Total recorded renders (held events only).
    pub fn total_renders(&self) -> usize {
        self.events.len()
    }

    /// Sum of held render durations, in milliseconds.
    pub fn total_time_ms(&self) -> f64 {
        self.events.iter().map(RenderEvent::duration_ms).sum()
    }

    /// Aggregates for one component name, or `None` if it never
    /// rendered (in the held events).
    pub fn stats_for(&self, name: &str) -> Option<ComponentStats> {
        let mut stats: Option<ComponentStats> = None;
        for event in self.events.iter().filter(|event| event.name == name) {
            accumulate(&mut stats, event);
        }
        stats
    }

    /// Aggregates for every component, slowest total time first
    /// (ties broken by name).
    pub fn all_stats(&self) -> Vec<ComponentStats> {
        let mut grouped: Vec<(String, Option<ComponentStats>)> = Vec::new();
        for event in &self.events {
            if let Some((_, stats)) = grouped.iter_mut().find(|(name, _)| *name == event.name) {
                accumulate(stats, event);
            } else {
                let mut stats = None;
                accumulate(&mut stats, event);
                grouped.push((event.name.clone(), stats));
            }
        }
        let mut result: Vec<ComponentStats> =
            grouped.into_iter().filter_map(|(_, stats)| stats).collect();
        result.sort_by(|a, b| {
            b.total_ms
                .partial_cmp(&a.total_ms)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.name.cmp(&b.name))
        });
        result
    }

    /// The `limit` components with the highest total render time.
    pub fn slowest(&self, limit: usize) -> Vec<ComponentStats> {
        let mut stats = self.all_stats();
        stats.truncate(limit);
        stats
    }

    /// The single slowest recorded render, if any.
    pub fn slowest_event(&self) -> Option<&RenderEvent> {
        self.events.iter().max_by(|a, b| {
            a.duration_ms()
                .partial_cmp(&b.duration_ms())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    }

    /// Held renders longer than `budget_ms`, in recording order.
    pub fn events_over_budget(&self, budget_ms: f64) -> Vec<&RenderEvent> {
        self.events
            .iter()
            .filter(|event| event.duration_ms() > budget_ms)
            .collect()
    }

    /// Budget warnings against the configured budget
    /// ([`RenderProfiler::set_budget_ms`]); empty when no budget is set.
    pub fn budget_warnings(&self) -> Vec<BudgetWarning> {
        let Some(budget_ms) = self.budget_ms else {
            return Vec::new();
        };
        self.events_over_budget(budget_ms)
            .into_iter()
            .map(|event| BudgetWarning {
                event: event.clone(),
                budget_ms,
            })
            .collect()
    }

    /// How many held renders have each reason, in a stable order
    /// (mount, update, parent, props, state, context, manual),
    /// skipping reasons that never occurred.
    pub fn count_by_reason(&self) -> Vec<(RenderReason, usize)> {
        const ORDER: [RenderReason; 7] = [
            RenderReason::Mount,
            RenderReason::Update,
            RenderReason::Parent,
            RenderReason::Props,
            RenderReason::State,
            RenderReason::Context,
            RenderReason::Manual,
        ];
        ORDER
            .into_iter()
            .map(|reason| {
                (
                    reason,
                    self.events.iter().filter(|e| e.reason == reason).count(),
                )
            })
            .filter(|(_, count)| *count > 0)
            .collect()
    }

    /// A table of per-component aggregates, slowest total first.
    pub fn report_text(&self) -> String {
        if self.events.is_empty() {
            return "(no renders recorded)".to_string();
        }
        let mut lines = vec![format!(
            "{} renders, {} total",
            self.total_renders(),
            format_duration_ms(self.total_time_ms())
        )];
        for stats in self.all_stats() {
            lines.push(format!(
                "{}: {} renders ({} mounts, {} updates), total {}, avg {}, max {}, last {}",
                stats.name,
                stats.count,
                stats.mounts,
                stats.updates,
                format_duration_ms(stats.total_ms),
                format_duration_ms(stats.avg_ms()),
                format_duration_ms(stats.max_ms),
                format_duration_ms(stats.last_ms),
            ));
        }
        lines.join("\n")
    }

    /// Flamegraph-style text: one line per render in recording order,
    /// indented by tree depth, with a bar proportional to duration
    /// (the slowest held render gets a full 40-character bar).
    pub fn flamegraph_text(&self) -> String {
        if self.events.is_empty() {
            return "(no renders recorded)".to_string();
        }
        let max_ms = self
            .slowest_event()
            .map_or(0.0, RenderEvent::duration_ms)
            .max(f64::EPSILON);
        self.events
            .iter()
            .map(|event| {
                let bar_len = ((event.duration_ms() / max_ms) * 40.0).round() as usize;
                let bar = "#".repeat(bar_len.max(1));
                format!(
                    "{}{} [{}] {} {}",
                    "  ".repeat(event.depth),
                    event.name,
                    event.reason,
                    bar,
                    format_duration_ms(event.duration_ms()),
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn accumulate(stats: &mut Option<ComponentStats>, event: &RenderEvent) {
    let duration = event.duration_ms();
    match stats {
        None => {
            *stats = Some(ComponentStats {
                name: event.name.clone(),
                count: 1,
                total_ms: duration,
                max_ms: duration,
                min_ms: duration,
                last_ms: duration,
                last_render_at_ms: event.start_ms,
                mounts: usize::from(event.reason == RenderReason::Mount),
                updates: usize::from(event.reason != RenderReason::Mount),
            });
        }
        Some(stats) => {
            stats.count += 1;
            stats.total_ms += duration;
            stats.max_ms = stats.max_ms.max(duration);
            stats.min_ms = stats.min_ms.min(duration);
            stats.last_ms = duration;
            stats.last_render_at_ms = event.start_ms;
            if event.reason == RenderReason::Mount {
                stats.mounts += 1;
            } else {
                stats.updates += 1;
            }
        }
    }
}
