//! A repeatable list of string rows — tags, email recipients, line items —
//! each row a full [`Field`] with its own errors.

use crate::field::{Field, ValidateMode};
use crate::validator::Validator;

/// Rows of values under one name, with per-row validation.
///
/// Rows added later inherit the array's validators. Structural changes
/// (add/remove/move) rename rows to `name[index]`, which is also how their
/// errors are keyed in [`crate::FormErrors`] after a submit.
#[derive(Clone, Debug)]
pub struct FieldArray {
    name: String,
    rows: Vec<Field>,
    initial: Vec<String>,
    validators: Vec<Validator>,
    min_rows: Option<usize>,
    max_rows: Option<usize>,
    aggregate_errors: Vec<String>,
    mode: Option<ValidateMode>,
}

impl FieldArray {
    pub fn new<I, S>(name: impl Into<String>, initial: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let name = name.into();
        let initial: Vec<String> = initial.into_iter().map(Into::into).collect();
        let rows = initial
            .iter()
            .enumerate()
            .map(|(index, value)| Field::new(format!("{name}[{index}]"), value.clone()))
            .collect();
        Self {
            name,
            rows,
            initial,
            validators: Vec::new(),
            min_rows: None,
            max_rows: None,
            aggregate_errors: Vec::new(),
            mode: None,
        }
    }

    /// Builder: a validator applied to every row, present and future.
    pub fn validator(mut self, validator: Validator) -> Self {
        self.add_validator(validator);
        self
    }

    /// Builder: several row validators.
    pub fn with_validators(mut self, validators: impl IntoIterator<Item = Validator>) -> Self {
        for validator in validators {
            self.add_validator(validator);
        }
        self
    }

    /// Builder: at least this many rows are required.
    pub fn min_rows(mut self, min: usize) -> Self {
        self.min_rows = Some(min);
        self
    }

    /// Builder: at most this many rows are allowed.
    pub fn max_rows(mut self, max: usize) -> Self {
        self.max_rows = Some(max);
        self
    }

    /// Builder: override the form's [`ValidateMode`] for the rows.
    pub fn validate_mode(mut self, mode: ValidateMode) -> Self {
        self.mode = Some(mode);
        self
    }

    pub fn add_validator(&mut self, validator: Validator) {
        for row in &mut self.rows {
            row.add_validator(validator.clone());
        }
        self.validators.push(validator);
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn rows(&self) -> &[Field] {
        &self.rows
    }

    pub fn row(&self, index: usize) -> Option<&Field> {
        self.rows.get(index)
    }

    pub fn values(&self) -> Vec<String> {
        self.rows
            .iter()
            .map(|row| row.value().to_string())
            .collect()
    }

    pub fn value(&self, index: usize) -> Option<&str> {
        self.rows.get(index).map(Field::value)
    }

    /// The row values differ from the initial values (order included).
    pub fn is_dirty(&self) -> bool {
        self.values() != self.initial
    }

    pub fn touched(&self) -> bool {
        self.rows.iter().any(Field::touched)
    }

    /// Fresh check: row count within bounds and every row valid.
    pub fn is_valid(&self) -> bool {
        self.check_aggregate().is_empty() && self.rows.iter().all(Field::is_valid)
    }

    /// Recorded errors about the array itself (row count), not the rows.
    pub fn errors(&self) -> &[String] {
        &self.aggregate_errors
    }

    /// Recorded errors for one row.
    pub fn row_errors(&self, index: usize) -> Vec<String> {
        self.rows.get(index).map(Field::errors).unwrap_or_default()
    }

    fn make_row(&self, value: String) -> Field {
        let mut row = Field::new(format!("{}[{}]", self.name, self.rows.len()), value);
        for validator in &self.validators {
            row.add_validator(validator.clone());
        }
        if let Some(mode) = self.mode {
            row = row.validate_mode(mode);
        }
        row
    }

    fn rename_rows(&mut self) {
        for (index, row) in self.rows.iter_mut().enumerate() {
            row.set_name(format!("{}[{index}]", self.name));
        }
    }

    /// Append a row. Returns its index.
    pub fn push(&mut self, value: impl Into<String>) -> usize {
        let row = self.make_row(value.into());
        self.rows.push(row);
        self.rows.len() - 1
    }

    /// Insert a row at `index` (clamped to the end). Returns the index used.
    pub fn insert(&mut self, index: usize, value: impl Into<String>) -> usize {
        let index = index.min(self.rows.len());
        let row = self.make_row(value.into());
        self.rows.insert(index, row);
        self.rename_rows();
        index
    }

    /// Remove a row, returning its value.
    pub fn remove(&mut self, index: usize) -> Option<String> {
        if index >= self.rows.len() {
            return None;
        }
        let value = self.rows.remove(index).value().to_string();
        self.rename_rows();
        Some(value)
    }

    /// Move a row to a new position, shifting the rows in between.
    /// Returns `false` when either index is out of range.
    pub fn move_row(&mut self, from: usize, to: usize) -> bool {
        if from >= self.rows.len() || to >= self.rows.len() {
            return false;
        }
        let row = self.rows.remove(from);
        self.rows.insert(to, row);
        self.rename_rows();
        true
    }

    pub fn swap(&mut self, a: usize, b: usize) -> bool {
        if a >= self.rows.len() || b >= self.rows.len() {
            return false;
        }
        self.rows.swap(a, b);
        self.rename_rows();
        true
    }

    /// Remove all rows.
    pub fn clear(&mut self) {
        self.rows.clear();
    }

    /// Replace all rows (e.g. from a urlencoded submission). Rows are
    /// untouched and their initial values follow the array's, so the array
    /// is dirty exactly when the new values differ from the initial ones.
    pub fn set_values<I, S>(&mut self, values: I)
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.rows = values
            .into_iter()
            .map(|value| self.make_row(value.into()))
            .collect();
        self.rename_rows();
    }

    pub fn set_value(&mut self, index: usize, value: impl Into<String>) -> bool {
        self.set_value_with_mode(index, value, self.effective_mode(None))
    }

    pub(crate) fn set_value_with_mode(
        &mut self,
        index: usize,
        value: impl Into<String>,
        form_mode: ValidateMode,
    ) -> bool {
        match self.rows.get_mut(index) {
            Some(row) => {
                let mode = row.mode_override().unwrap_or(form_mode);
                row.set_value_with_mode(value, mode);
                true
            }
            None => false,
        }
    }

    pub fn blur(&mut self, index: usize) -> bool {
        self.blur_with_mode(index, self.effective_mode(None))
    }

    pub(crate) fn blur_with_mode(&mut self, index: usize, form_mode: ValidateMode) -> bool {
        match self.rows.get_mut(index) {
            Some(row) => {
                let mode = row.mode_override().unwrap_or(form_mode);
                row.blur_with_mode(mode);
                true
            }
            None => false,
        }
    }

    pub(crate) fn effective_mode(&self, form_mode: Option<ValidateMode>) -> ValidateMode {
        self.mode.or(form_mode).unwrap_or_default()
    }

    pub fn mark_all_touched(&mut self) {
        for row in &mut self.rows {
            row.mark_touched();
        }
    }

    fn check_aggregate(&self) -> Vec<String> {
        let mut errors = Vec::new();
        if let Some(min) = self.min_rows {
            if self.rows.len() < min {
                errors.push(format!("Add at least {min} {}", plural(min)));
            }
        }
        if let Some(max) = self.max_rows {
            if self.rows.len() > max {
                errors.push(format!("Add at most {max} {}", plural(max)));
            }
        }
        errors
    }

    /// Validate the row count and every row, recording errors.
    pub fn validate(&mut self) -> bool {
        self.aggregate_errors = self.check_aggregate();
        // Every row validates even after a failure, so all errors record.
        let mut rows_valid = true;
        for row in &mut self.rows {
            rows_valid &= row.validate();
        }
        rows_valid && self.aggregate_errors.is_empty()
    }

    /// Clear recorded aggregate and per-row errors.
    pub fn clear_errors(&mut self) {
        self.aggregate_errors.clear();
        for row in &mut self.rows {
            row.clear_errors();
        }
    }

    /// Back to the initial rows: untouched, no errors.
    pub fn reset(&mut self) {
        let initial = self.initial.clone();
        self.set_values(initial);
        self.aggregate_errors.clear();
    }

    /// Make `values` both the current and the initial rows.
    pub fn reset_to<I, S>(&mut self, values: I)
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.initial = values.into_iter().map(Into::into).collect();
        self.reset();
    }
}

fn plural(count: usize) -> &'static str {
    if count == 1 { "entry" } else { "entries" }
}
