//! String key/value snapshots of props and state.
//!
//! Devtools cannot inspect arbitrary Rust values, so instrumentation code
//! formats the values it cares about into a [`Snapshot`]: an ordered list
//! of `key = value` string pairs. Snapshots are what the component tree,
//! the state inspector and the report exporters all share.

use std::fmt;

/// An ordered set of `key = value` string pairs.
///
/// Keys are unique: [`Snapshot::set`] replaces an existing key in place
/// (keeping its position) instead of appending a duplicate. Insertion
/// order is preserved, which keeps pretty-printed output stable.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
    entries: Vec<(String, String)>,
}

impl Snapshot {
    /// An empty snapshot.
    pub fn new() -> Self {
        Self::default()
    }

    /// Build a snapshot from `(key, value)` pairs. Later pairs win when a
    /// key repeats.
    pub fn from_pairs<K, V>(pairs: impl IntoIterator<Item = (K, V)>) -> Self
    where
        K: Into<String>,
        V: Into<String>,
    {
        let mut snapshot = Self::new();
        for (key, value) in pairs {
            snapshot.set(key, value);
        }
        snapshot
    }

    /// Insert or replace `key`, returning the previous value if any.
    pub fn set(&mut self, key: impl Into<String>, value: impl Into<String>) -> Option<String> {
        let key = key.into();
        let value = value.into();
        if let Some(entry) = self
            .entries
            .iter_mut()
            .find(|(existing, _)| *existing == key)
        {
            return Some(std::mem::replace(&mut entry.1, value));
        }
        self.entries.push((key, value));
        None
    }

    /// Builder form of [`Snapshot::set`].
    pub fn with(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.set(key, value);
        self
    }

    /// The value for `key`, if present.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|(existing, _)| existing == key)
            .map(|(_, value)| value.as_str())
    }

    /// Whether `key` is present.
    pub fn contains(&self, key: &str) -> bool {
        self.get(key).is_some()
    }

    /// Remove `key`, returning its value if it was present.
    pub fn remove(&mut self, key: &str) -> Option<String> {
        let position = self
            .entries
            .iter()
            .position(|(existing, _)| existing == key)?;
        Some(self.entries.remove(position).1)
    }

    /// Remove every entry.
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Number of entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether there are no entries.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Iterate `(key, value)` pairs in insertion order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.entries
            .iter()
            .map(|(key, value)| (key.as_str(), value.as_str()))
    }

    /// The keys, in insertion order.
    pub fn keys(&self) -> Vec<&str> {
        self.entries.iter().map(|(key, _)| key.as_str()).collect()
    }

    /// A clone of the underlying pairs.
    pub fn to_pairs(&self) -> Vec<(String, String)> {
        self.entries.clone()
    }

    /// Diff this snapshot (the "before") against `other` (the "after").
    pub fn diff(&self, other: &Snapshot) -> SnapshotDiff {
        diff_snapshots(self, other)
    }

    /// One-line rendering such as `{count=3, label=hi}` (`{}` when empty).
    pub fn format_inline(&self) -> String {
        if self.entries.is_empty() {
            return "{}".to_string();
        }
        let body = self
            .entries
            .iter()
            .map(|(key, value)| format!("{key}={value}"))
            .collect::<Vec<_>>()
            .join(", ");
        format!("{{{body}}}")
    }
}

impl fmt::Display for Snapshot {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.format_inline())
    }
}

impl FromIterator<(String, String)> for Snapshot {
    fn from_iter<T: IntoIterator<Item = (String, String)>>(iter: T) -> Self {
        Self::from_pairs(iter)
    }
}

impl<'a> FromIterator<(&'a str, &'a str)> for Snapshot {
    fn from_iter<T: IntoIterator<Item = (&'a str, &'a str)>>(iter: T) -> Self {
        Self::from_pairs(iter)
    }
}

/// One key whose value changed between two snapshots.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedValue {
    /// The key that changed.
    pub key: String,
    /// The value before.
    pub before: String,
    /// The value after.
    pub after: String,
}

/// The difference between two snapshots.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SnapshotDiff {
    /// Keys present only in the "after" snapshot, with their values.
    pub added: Vec<(String, String)>,
    /// Keys present only in the "before" snapshot, with their values.
    pub removed: Vec<(String, String)>,
    /// Keys present in both whose value changed.
    pub changed: Vec<ChangedValue>,
}

impl SnapshotDiff {
    /// Whether nothing was added, removed or changed.
    pub fn is_empty(&self) -> bool {
        self.added.is_empty() && self.removed.is_empty() && self.changed.is_empty()
    }

    /// Total number of differing keys.
    pub fn len(&self) -> usize {
        self.added.len() + self.removed.len() + self.changed.len()
    }

    /// Human-readable lines, e.g. `+ label = hi`, `- old = 1`,
    /// `~ count: 2 -> 3`. Empty when there is no difference.
    pub fn format_lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (key, value) in &self.added {
            lines.push(format!("+ {key} = {value}"));
        }
        for (key, value) in &self.removed {
            lines.push(format!("- {key} = {value}"));
        }
        for change in &self.changed {
            lines.push(format!(
                "~ {}: {} -> {}",
                change.key, change.before, change.after
            ));
        }
        lines
    }
}

impl fmt::Display for SnapshotDiff {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_empty() {
            return formatter.write_str("(no changes)");
        }
        formatter.write_str(&self.format_lines().join("\n"))
    }
}

/// Diff `before` against `after`: keys only in `after` are added, keys
/// only in `before` are removed, keys in both with different values are
/// changed. Ordering follows each snapshot's insertion order.
pub fn diff_snapshots(before: &Snapshot, after: &Snapshot) -> SnapshotDiff {
    let mut diff = SnapshotDiff::default();
    for (key, value) in after.iter() {
        match before.get(key) {
            None => diff.added.push((key.to_string(), value.to_string())),
            Some(previous) if previous != value => diff.changed.push(ChangedValue {
                key: key.to_string(),
                before: previous.to_string(),
                after: value.to_string(),
            }),
            Some(_) => {}
        }
    }
    for (key, value) in before.iter() {
        if !after.contains(key) {
            diff.removed.push((key.to_string(), value.to_string()));
        }
    }
    diff
}

/// Normalise an injected timestamp/duration: non-finite values become
/// `0.0` so reports never print `NaN`/`inf` from a bad clock reading.
pub(crate) fn clean_ms(value: f64) -> f64 {
    if value.is_finite() { value } else { 0.0 }
}

/// A non-negative duration in milliseconds; backwards or non-finite
/// intervals clamp to `0.0`.
pub(crate) fn duration_ms(start_ms: f64, end_ms: f64) -> f64 {
    let duration = clean_ms(end_ms) - clean_ms(start_ms);
    if duration.is_finite() && duration > 0.0 {
        duration
    } else {
        0.0
    }
}

/// Format a millisecond duration for reports: `0.42 ms`, `12.3 ms`,
/// `1.20 s`.
pub fn format_duration_ms(duration_ms: f64) -> String {
    let duration_ms = clean_ms(duration_ms).max(0.0);
    if duration_ms >= 1000.0 {
        format!("{:.2} s", duration_ms / 1000.0)
    } else if duration_ms >= 10.0 {
        format!("{duration_ms:.1} ms")
    } else {
        format!("{duration_ms:.2} ms")
    }
}
