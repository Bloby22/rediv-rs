//! Performance marks and measures, modelled on the browser's
//! `performance.mark()` / `performance.measure()` but with injected
//! timestamps so they work (and test) anywhere.

use crate::snapshot::{clean_ms, duration_ms, format_duration_ms};

/// A named point in time.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    /// Mark name, e.g. `app-start`, `first-render`.
    pub name: String,
    /// Injected timestamp in milliseconds.
    pub at_ms: f64,
    /// Monotonic sequence number (starts at 1), so repeated marks
    /// with the same name stay distinguishable.
    pub sequence: u64,
}

/// A named duration between two points in time.
#[derive(Clone, Debug, PartialEq)]
pub struct Measure {
    /// Measure name, e.g. `time-to-first-render`.
    pub name: String,
    /// Start timestamp in milliseconds.
    pub start_ms: f64,
    /// End timestamp in milliseconds.
    pub end_ms: f64,
}

impl Measure {
    /// A measure between two injected timestamps.
    pub fn new(name: impl Into<String>, start_ms: f64, end_ms: f64) -> Self {
        Self {
            name: name.into(),
            start_ms: clean_ms(start_ms),
            end_ms: clean_ms(end_ms),
        }
    }

    /// Duration in milliseconds; backwards intervals clamp to `0`.
    pub fn duration_ms(&self) -> f64 {
        duration_ms(self.start_ms, self.end_ms)
    }
}

/// A collection of marks and the measures taken between them.
///
/// Marking the same name twice keeps both marks;
/// [`PerformanceMarks::measure`] and [`PerformanceMarks::mark_named`]
/// use the most recent one, like the browser API.
#[derive(Clone, Debug, Default)]
pub struct PerformanceMarks {
    marks: Vec<Mark>,
    measures: Vec<Measure>,
    next_sequence: u64,
}

impl PerformanceMarks {
    /// No marks, no measures.
    pub fn new() -> Self {
        Self {
            marks: Vec::new(),
            measures: Vec::new(),
            next_sequence: 1,
        }
    }

    /// Record a mark at `at_ms`. Returns the stored mark.
    pub fn mark(&mut self, name: impl Into<String>, at_ms: f64) -> &Mark {
        let sequence = self.next_sequence;
        self.next_sequence += 1;
        self.marks.push(Mark {
            name: name.into(),
            at_ms: clean_ms(at_ms),
            sequence,
        });
        self.marks.last().expect("just pushed")
    }

    /// The most recent mark with this name, if any.
    pub fn mark_named(&self, name: &str) -> Option<&Mark> {
        self.marks.iter().rev().find(|mark| mark.name == name)
    }

    /// All marks with this name, oldest first.
    pub fn marks_named<'a>(&'a self, name: &str) -> Vec<&'a Mark> {
        self.marks.iter().filter(|mark| mark.name == name).collect()
    }

    /// All marks, in recording order.
    pub fn marks(&self) -> &[Mark] {
        &self.marks
    }

    /// Milliseconds between the most recent `start` and `end` marks,
    /// or `None` when either mark is missing. Does not store a
    /// measure; see [`PerformanceMarks::measure`].
    pub fn duration_between(&self, start: &str, end: &str) -> Option<f64> {
        let start = self.mark_named(start)?;
        let end = self.mark_named(end)?;
        Some(duration_ms(start.at_ms, end.at_ms))
    }

    /// Measure between the most recent `start_mark` and `end_mark`,
    /// store it under `name` and return it. `None` (and nothing
    /// stored) when either mark is missing.
    pub fn measure(
        &mut self,
        name: impl Into<String>,
        start_mark: &str,
        end_mark: &str,
    ) -> Option<&Measure> {
        let start_ms = self.mark_named(start_mark)?.at_ms;
        let end_ms = self.mark_named(end_mark)?.at_ms;
        self.measures.push(Measure::new(name, start_ms, end_ms));
        self.measures.last()
    }

    /// Store a measure between two raw injected timestamps.
    pub fn measure_between(
        &mut self,
        name: impl Into<String>,
        start_ms: f64,
        end_ms: f64,
    ) -> &Measure {
        self.measures.push(Measure::new(name, start_ms, end_ms));
        self.measures.last().expect("just pushed")
    }

    /// All stored measures, in recording order.
    pub fn measures(&self) -> &[Measure] {
        &self.measures
    }

    /// Stored measures with this name, oldest first.
    pub fn measures_named<'a>(&'a self, name: &str) -> Vec<&'a Measure> {
        self.measures
            .iter()
            .filter(|measure| measure.name == name)
            .collect()
    }

    /// The `limit` longest measures, longest first.
    pub fn slowest_measures(&self, limit: usize) -> Vec<&Measure> {
        let mut measures: Vec<&Measure> = self.measures.iter().collect();
        measures.sort_by(|a, b| {
            b.duration_ms()
                .partial_cmp(&a.duration_ms())
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.name.cmp(&b.name))
        });
        measures.truncate(limit);
        measures
    }

    /// Remove every mark with this name; returns how many were removed.
    pub fn clear_marks(&mut self, name: &str) -> usize {
        let before = self.marks.len();
        self.marks.retain(|mark| mark.name != name);
        before - self.marks.len()
    }

    /// Remove every measure with this name; returns how many were
    /// removed.
    pub fn clear_measures(&mut self, name: &str) -> usize {
        let before = self.measures.len();
        self.measures.retain(|measure| measure.name != name);
        before - self.measures.len()
    }

    /// Forget all marks and measures.
    pub fn clear(&mut self) {
        self.marks.clear();
        self.measures.clear();
    }

    /// Marks then measures, one per line.
    pub fn report_text(&self) -> String {
        if self.marks.is_empty() && self.measures.is_empty() {
            return "(no marks or measures)".to_string();
        }
        let mut lines = Vec::new();
        for mark in &self.marks {
            lines.push(format!("mark {} at {:.1}ms", mark.name, mark.at_ms));
        }
        for measure in &self.measures {
            lines.push(format!(
                "measure {}: {} ({:.1}ms -> {:.1}ms)",
                measure.name,
                format_duration_ms(measure.duration_ms()),
                measure.start_ms,
                measure.end_ms,
            ));
        }
        lines.join("\n")
    }
}
