//! State inspection: named snapshots over time, diffs between them,
//! and a time-travel cursor over the recorded history.
//!
//! Instrumentation records a [`Snapshot`] whenever interesting state
//! changes (a store dispatch, a hook update, a form submit). The
//! inspector keeps a bounded history across all names so a panel can
//! answer "what changed, and when" and step backwards through it.
//! Time travel here is inspection only — it never writes state back
//! into the app.

use std::collections::VecDeque;

use crate::snapshot::{Snapshot, SnapshotDiff, clean_ms};

/// One recorded state snapshot.
#[derive(Clone, Debug, PartialEq)]
pub struct StateRecord {
    /// Monotonic sequence number within the inspector (starts at 1).
    pub sequence: u64,
    /// Which state this is, e.g. `counter-store` or `Counter#2`.
    pub name: String,
    /// Optional label for what caused the change, e.g. `Increment`.
    pub label: Option<String>,
    /// Injected timestamp in milliseconds.
    pub at_ms: f64,
    /// The snapshot itself.
    pub snapshot: Snapshot,
}

/// Default number of state records kept before the oldest are dropped.
pub const DEFAULT_STATE_CAPACITY: usize = 200;

/// Bounded history of named state snapshots with a time-travel cursor.
///
/// The cursor indexes into the whole history (all names interleaved,
/// in recording order). Recording a new snapshot moves the cursor to
/// the latest record; eviction of old records shifts it so it keeps
/// pointing at the same record when possible.
#[derive(Clone, Debug)]
pub struct StateInspector {
    history: VecDeque<StateRecord>,
    capacity: usize,
    next_sequence: u64,
    cursor: Option<usize>,
    dropped: usize,
}

impl Default for StateInspector {
    fn default() -> Self {
        Self::new()
    }
}

impl StateInspector {
    /// An inspector keeping the last [`DEFAULT_STATE_CAPACITY`] records.
    pub fn new() -> Self {
        Self::with_capacity(DEFAULT_STATE_CAPACITY)
    }

    /// An inspector keeping the last `capacity` records. A capacity of
    /// `0` records nothing (every record counts as dropped).
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            history: VecDeque::new(),
            capacity,
            next_sequence: 1,
            cursor: None,
            dropped: 0,
        }
    }

    /// Record a snapshot of `name` at `at_ms`. Returns its sequence
    /// number, or `None` when the capacity is `0`.
    pub fn record(
        &mut self,
        name: impl Into<String>,
        snapshot: Snapshot,
        at_ms: f64,
    ) -> Option<u64> {
        self.record_labeled(name, None, snapshot, at_ms)
    }

    /// Record a snapshot with a label for what caused the change
    /// (an action name, an event, …).
    pub fn record_labeled(
        &mut self,
        name: impl Into<String>,
        label: Option<String>,
        snapshot: Snapshot,
        at_ms: f64,
    ) -> Option<u64> {
        if self.capacity == 0 {
            self.dropped += 1;
            return None;
        }
        if self.history.len() == self.capacity {
            self.history.pop_front();
            self.dropped += 1;
            // Keep the cursor on the same record after the shift.
            self.cursor = self.cursor.map(|index| index.saturating_sub(1));
        }
        let sequence = self.next_sequence;
        self.next_sequence += 1;
        self.history.push_back(StateRecord {
            sequence,
            name: name.into(),
            label,
            at_ms: clean_ms(at_ms),
            snapshot,
        });
        self.cursor = Some(self.history.len() - 1);
        Some(sequence)
    }

    /// All held records, oldest first.
    pub fn history(&self) -> impl Iterator<Item = &StateRecord> {
        self.history.iter()
    }

    /// How many records are held.
    pub fn len(&self) -> usize {
        self.history.len()
    }

    /// Whether no records are held.
    pub fn is_empty(&self) -> bool {
        self.history.is_empty()
    }

    /// How many records were dropped because the history was full.
    pub fn dropped(&self) -> usize {
        self.dropped
    }

    /// Forget all history (sequence numbers keep counting up).
    pub fn clear(&mut self) {
        self.history.clear();
        self.cursor = None;
        self.dropped = 0;
    }

    /// Distinct state names seen, in first-seen order.
    pub fn names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = Vec::new();
        for record in &self.history {
            if !names.contains(&record.name.as_str()) {
                names.push(record.name.as_str());
            }
        }
        names
    }

    /// Records for one state name, oldest first.
    pub fn history_for<'a>(&'a self, name: &str) -> Vec<&'a StateRecord> {
        self.history
            .iter()
            .filter(|record| record.name == name)
            .collect()
    }

    /// The most recent record for `name`, if any.
    pub fn latest(&self, name: &str) -> Option<&StateRecord> {
        self.history.iter().rev().find(|record| record.name == name)
    }

    /// The record for `name` in effect at `at_ms`: the latest one
    /// recorded at or before that time.
    pub fn snapshot_at(&self, name: &str, at_ms: f64) -> Option<&StateRecord> {
        self.history
            .iter()
            .filter(|record| record.name == name && record.at_ms <= at_ms)
            .max_by(|a, b| {
                a.at_ms
                    .partial_cmp(&b.at_ms)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| a.sequence.cmp(&b.sequence))
            })
    }

    /// Diff between the last two records for `name`; `None` when fewer
    /// than two records exist for it.
    pub fn diff_latest(&self, name: &str) -> Option<SnapshotDiff> {
        let records = self.history_for(name);
        let (before, after) = match records.as_slice() {
            [.., before, after] => (before, after),
            _ => return None,
        };
        Some(before.snapshot.diff(&after.snapshot))
    }

    /// Diff between two records identified by sequence number.
    pub fn diff_between(&self, before_sequence: u64, after_sequence: u64) -> Option<SnapshotDiff> {
        let before = self
            .history
            .iter()
            .find(|record| record.sequence == before_sequence)?;
        let after = self
            .history
            .iter()
            .find(|record| record.sequence == after_sequence)?;
        Some(before.snapshot.diff(&after.snapshot))
    }

    // --- Time-travel cursor (inspection only) ---

    /// Index of the cursor in the history, if any record exists.
    pub fn cursor_index(&self) -> Option<usize> {
        self.cursor
    }

    /// The record under the cursor.
    pub fn current(&self) -> Option<&StateRecord> {
        self.cursor.and_then(|index| self.history.get(index))
    }

    /// Whether the cursor is on the most recent record.
    pub fn is_at_latest(&self) -> bool {
        match self.cursor {
            Some(index) => index + 1 == self.history.len(),
            None => true,
        }
    }

    /// Move the cursor one record into the past. Returns the record
    /// now under the cursor, or `None` when already at the oldest
    /// (the cursor does not move) or the history is empty.
    pub fn step_back(&mut self) -> Option<&StateRecord> {
        let index = self.cursor?;
        if index == 0 {
            return None;
        }
        self.cursor = Some(index - 1);
        self.current()
    }

    /// Move the cursor one record towards the present. Returns the
    /// record now under the cursor, or `None` when already at the
    /// latest (the cursor does not move) or the history is empty.
    pub fn step_forward(&mut self) -> Option<&StateRecord> {
        let index = self.cursor?;
        if index + 1 >= self.history.len() {
            return None;
        }
        self.cursor = Some(index + 1);
        self.current()
    }

    /// Jump the cursor to `index` in the history. `false` (and no
    /// move) when out of range.
    pub fn jump_to(&mut self, index: usize) -> bool {
        if index < self.history.len() {
            self.cursor = Some(index);
            true
        } else {
            false
        }
    }

    /// Jump the cursor to the record with this sequence number.
    pub fn jump_to_sequence(&mut self, sequence: u64) -> bool {
        match self
            .history
            .iter()
            .position(|record| record.sequence == sequence)
        {
            Some(index) => {
                self.cursor = Some(index);
                true
            }
            None => false,
        }
    }

    /// Move the cursor back to the most recent record.
    pub fn jump_to_latest(&mut self) {
        self.cursor = self.history.len().checked_sub(1);
    }

    /// Diff between the record under the cursor and the previous
    /// record *of the same state name* — "what did this step change".
    pub fn diff_at_cursor(&self) -> Option<SnapshotDiff> {
        let index = self.cursor?;
        let current = self.history.get(index)?;
        let previous = self
            .history
            .iter()
            .take(index)
            .rev()
            .find(|record| record.name == current.name)?;
        Some(previous.snapshot.diff(&current.snapshot))
    }

    /// One line per record: `#3 [120.0ms] counter-store (Increment)
    /// {count=3}`.
    pub fn report_text(&self) -> String {
        if self.history.is_empty() {
            return "(no state snapshots recorded)".to_string();
        }
        self.history
            .iter()
            .map(|record| {
                let label = record
                    .label
                    .as_deref()
                    .map_or_else(String::new, |label| format!(" ({label})"));
                format!(
                    "#{} [{:.1}ms] {}{} {}",
                    record.sequence,
                    record.at_ms,
                    record.name,
                    label,
                    record.snapshot.format_inline(),
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}
