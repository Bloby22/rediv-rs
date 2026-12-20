//! The [`Form`] aggregate: named fields, field arrays, cross-field rules,
//! submit/reset, and urlencoded import/export.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::array::FieldArray;
use crate::field::{Field, FieldKind, ValidateMode};
use crate::parse::{self, Date, FieldError};
use crate::urlencoded::{self, DecodeError};
use crate::validator::Validator;

/// Scalar field values by name, as returned by a successful submit.
pub type FormValues = BTreeMap<String, String>;

/// Recorded errors by field name. Array rows are keyed `name[index]`,
/// array-level errors under the array's own name.
pub type FormErrors = BTreeMap<String, Vec<String>>;

/// A cross-field rule: inspect the whole form, return `(field, message)`
/// pairs for every problem found. Runs after per-field validation; its
/// messages are recorded on the named fields.
pub type CrossValidator = Arc<dyn Fn(&Form) -> Vec<(String, String)> + Send + Sync>;

/// What a successful [`Form::submit`] hands back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Submitted {
    /// Scalar field values by name (checkboxes as `"true"`/`"false"`).
    pub values: FormValues,
    /// Field-array rows by array name, in row order.
    pub arrays: BTreeMap<String, Vec<String>>,
}

impl Submitted {
    pub fn get(&self, name: &str) -> Option<&str> {
        self.values.get(name).map(String::as_str)
    }

    pub fn array(&self, name: &str) -> Option<&[String]> {
        self.arrays.get(name).map(Vec::as_slice)
    }
}

/// A form: named string fields plus optional field arrays.
///
/// ```
/// use rediv_form::{Form, Validator};
///
/// let mut form = Form::new()
///     .field_with("email", "", [Validator::required(), Validator::email()])
///     .field_with("password", "", [Validator::required(), Validator::min_length(8)])
///     .field("confirm", "")
///     .rule_equals("password", "confirm");
///
/// form.set_value("email", "ada@example.com");
/// form.set_value("password", "correct horse");
/// form.set_value("confirm", "correct horse");
/// let submitted = form.submit().expect("valid form");
/// assert_eq!(submitted.get("email"), Some("ada@example.com"));
/// ```
///
/// Adding a field or array under a name that already exists replaces the
/// previous one (a name is either a field or an array, never both).
#[derive(Clone, Default)]
pub struct Form {
    fields: Vec<Field>,
    arrays: Vec<FieldArray>,
    cross: Vec<CrossValidator>,
    mode: ValidateMode,
}

impl std::fmt::Debug for Form {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Form")
            .field("fields", &self.fields)
            .field("arrays", &self.arrays)
            .field("cross_validators", &self.cross.len())
            .field("mode", &self.mode)
            .finish()
    }
}

impl Form {
    pub fn new() -> Self {
        Self::default()
    }

    /// Builder: when validation runs automatically (default
    /// [`ValidateMode::OnChange`]). Fields and arrays may override it.
    pub fn validate_mode(mut self, mode: ValidateMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn mode(&self) -> ValidateMode {
        self.mode
    }

    /// Builder: a plain text field.
    pub fn field(self, name: impl Into<String>, initial: impl Into<String>) -> Self {
        self.add_field(Field::new(name, initial))
    }

    /// Builder: a text field with validators.
    pub fn field_with(
        self,
        name: impl Into<String>,
        initial: impl Into<String>,
        validators: impl IntoIterator<Item = Validator>,
    ) -> Self {
        self.add_field(Field::new(name, initial).with_validators(validators))
    }

    /// Builder: a checkbox field (`"true"`/`"false"` value).
    pub fn checkbox(self, name: impl Into<String>, checked: bool) -> Self {
        self.add_field(Field::checkbox(name, checked))
    }

    /// Builder: add a prepared [`Field`], replacing any field/array with
    /// the same name.
    pub fn add_field(mut self, field: Field) -> Self {
        self.arrays.retain(|array| array.name() != field.name());
        match self.fields.iter_mut().find(|f| f.name() == field.name()) {
            Some(existing) => *existing = field,
            None => self.fields.push(field),
        }
        self
    }

    /// Builder: a field array with initial rows.
    pub fn array<I, S>(self, name: impl Into<String>, initial: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.add_array(FieldArray::new(name, initial))
    }

    /// Builder: add a prepared [`FieldArray`], replacing any field/array
    /// with the same name.
    pub fn add_array(mut self, array: FieldArray) -> Self {
        self.fields.retain(|field| field.name() != array.name());
        match self.arrays.iter_mut().find(|a| a.name() == array.name()) {
            Some(existing) => *existing = array,
            None => self.arrays.push(array),
        }
        self
    }

    /// Builder: a cross-field rule closure.
    pub fn cross_validator<F>(mut self, rule: F) -> Self
    where
        F: Fn(&Form) -> Vec<(String, String)> + Send + Sync + 'static,
    {
        self.cross.push(Arc::new(rule));
        self
    }

    /// Builder: `confirm` must equal `field` (the password-confirmation
    /// rule). The error is recorded on `confirm`, and only once `field`
    /// is non-empty, so an untouched form does not complain twice.
    pub fn rule_equals(self, field: impl Into<String>, confirm: impl Into<String>) -> Self {
        self.rule_equals_message(field, confirm, "Does not match")
    }

    /// [`Form::rule_equals`] with a custom message.
    pub fn rule_equals_message(
        self,
        field: impl Into<String>,
        confirm: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        let (field, confirm, message) = (field.into(), confirm.into(), message.into());
        self.cross_validator(move |form| {
            let expected = form.value(&field).unwrap_or("");
            let actual = form.value(&confirm).unwrap_or("");
            if !expected.is_empty() && expected != actual {
                vec![(confirm.clone(), message.clone())]
            } else {
                Vec::new()
            }
        })
    }

    pub fn fields(&self) -> &[Field] {
        &self.fields
    }

    pub fn arrays(&self) -> &[FieldArray] {
        &self.arrays
    }

    pub fn field_names(&self) -> Vec<&str> {
        self.fields.iter().map(Field::name).collect()
    }

    pub fn get(&self, name: &str) -> Option<&Field> {
        self.fields.iter().find(|field| field.name() == name)
    }

    pub fn get_mut(&mut self, name: &str) -> Option<&mut Field> {
        self.fields.iter_mut().find(|field| field.name() == name)
    }

    pub fn get_array(&self, name: &str) -> Option<&FieldArray> {
        self.arrays.iter().find(|array| array.name() == name)
    }

    pub fn get_array_mut(&mut self, name: &str) -> Option<&mut FieldArray> {
        self.arrays.iter_mut().find(|array| array.name() == name)
    }

    pub fn has_field(&self, name: &str) -> bool {
        self.get(name).is_some() || self.get_array(name).is_some()
    }

    /// Remove a field or array by name. Returns whether anything was removed.
    pub fn remove_field(&mut self, name: &str) -> bool {
        let before = self.fields.len() + self.arrays.len();
        self.fields.retain(|field| field.name() != name);
        self.arrays.retain(|array| array.name() != name);
        self.fields.len() + self.arrays.len() != before
    }

    pub fn value(&self, name: &str) -> Option<&str> {
        self.get(name).map(Field::value)
    }

    /// Scalar values by name, in a map.
    pub fn values(&self) -> FormValues {
        self.fields
            .iter()
            .map(|field| (field.name().to_string(), field.value().to_string()))
            .collect()
    }

    pub fn array_values(&self, name: &str) -> Option<Vec<String>> {
        self.get_array(name).map(FieldArray::values)
    }

    /// Any field or array differs from its initial value(s).
    pub fn is_dirty(&self) -> bool {
        self.fields.iter().any(Field::is_dirty) || self.arrays.iter().any(FieldArray::is_dirty)
    }

    /// Any field or row was touched.
    pub fn is_touched(&self) -> bool {
        self.fields.iter().any(Field::touched) || self.arrays.iter().any(FieldArray::touched)
    }

    /// Every field and row was touched (true after a submit attempt).
    pub fn all_touched(&self) -> bool {
        self.fields.iter().all(Field::touched)
            && self
                .arrays
                .iter()
                .all(|array| array.rows().iter().all(Field::touched))
    }

    /// Fresh validity: per-field validators, cross-field rules, arrays and
    /// manual errors, computed from current values without recording
    /// anything. Recorded errors may lag behind in
    /// [`ValidateMode::OnSubmit`]; this does not.
    pub fn is_valid(&self) -> bool {
        self.fields.iter().all(Field::is_valid)
            && self.arrays.iter().all(FieldArray::is_valid)
            && self.cross.iter().all(|rule| rule(self).is_empty())
    }

    /// Recorded errors only (from the last validation, plus manual ones).
    pub fn errors(&self) -> FormErrors {
        let mut errors = FormErrors::new();
        for field in &self.fields {
            if field.has_errors() {
                errors.insert(field.name().to_string(), field.errors());
            }
        }
        for array in &self.arrays {
            if !array.errors().is_empty() {
                errors.insert(array.name().to_string(), array.errors().to_vec());
            }
            for row in array.rows() {
                if row.has_errors() {
                    errors.insert(row.name().to_string(), row.errors());
                }
            }
        }
        errors
    }

    /// Set a scalar field's value. Cross-field rules make single-field
    /// revalidation unsafe, so in [`ValidateMode::OnChange`] the whole
    /// form revalidates (errors are recorded everywhere, but only shown
    /// for touched fields). Returns `false` for unknown names.
    pub fn set_value(&mut self, name: &str, value: impl Into<String>) -> bool {
        let form_mode = self.mode;
        let Some(field) = self.get_mut(name) else {
            return false;
        };
        let mode = field.mode_override().unwrap_or(form_mode);
        field.set_value_with_mode(value, ValidateMode::OnSubmit);
        if mode == ValidateMode::OnChange {
            self.validate();
        }
        true
    }

    /// Set a checkbox field from a boolean.
    pub fn set_checked(&mut self, name: &str, checked: bool) -> bool {
        self.set_value(name, if checked { "true" } else { "false" })
    }

    /// Set one array row's value; whole-form revalidation in
    /// [`ValidateMode::OnChange`], as with [`Form::set_value`].
    pub fn set_array_value(&mut self, name: &str, index: usize, value: impl Into<String>) -> bool {
        let form_mode = self.mode;
        let Some(array) = self.get_array_mut(name) else {
            return false;
        };
        let mode = array.effective_mode(Some(form_mode));
        if !array.set_value_with_mode(index, value, ValidateMode::OnSubmit) {
            return false;
        }
        if mode == ValidateMode::OnChange {
            self.validate();
        }
        true
    }

    /// Mark a field touched and validate per its mode.
    pub fn blur(&mut self, name: &str) -> bool {
        let form_mode = self.mode;
        let Some(field) = self.get_mut(name) else {
            return false;
        };
        let mode = field.mode_override().unwrap_or(form_mode);
        field.blur_with_mode(ValidateMode::OnSubmit);
        if mode != ValidateMode::OnSubmit {
            self.validate();
        }
        true
    }

    /// Mark one array row touched and validate per its mode.
    pub fn blur_array_row(&mut self, name: &str, index: usize) -> bool {
        let form_mode = self.mode;
        let Some(array) = self.get_array_mut(name) else {
            return false;
        };
        let mode = array.effective_mode(Some(form_mode));
        if !array.blur_with_mode(index, ValidateMode::OnSubmit) {
            return false;
        }
        if mode != ValidateMode::OnSubmit {
            self.validate();
        }
        true
    }

    pub fn mark_all_touched(&mut self) {
        for field in &mut self.fields {
            field.mark_touched();
        }
        for array in &mut self.arrays {
            array.mark_all_touched();
        }
    }

    /// Record a manual error on a field (e.g. from a server response).
    pub fn set_error(&mut self, name: &str, message: impl Into<String>) -> bool {
        match self.get_mut(name) {
            Some(field) => {
                field.set_error(message);
                true
            }
            None => false,
        }
    }

    /// Clear recorded errors for one field.
    pub fn clear_errors(&mut self, name: &str) -> bool {
        match self.get_mut(name) {
            Some(field) => {
                field.clear_errors();
                true
            }
            None => false,
        }
    }

    pub fn clear_all_errors(&mut self) {
        for field in &mut self.fields {
            field.clear_errors();
        }
        for array in &mut self.arrays {
            array.clear_errors();
        }
    }

    /// Validate everything and record errors: per-field validators, then
    /// cross-field rules (appended to the named fields), then arrays.
    /// Manual errors are kept and count as invalid.
    pub fn validate(&mut self) -> bool {
        let mut valid = true;
        for field in &mut self.fields {
            valid &= field.validate();
        }
        // Cross rules inspect the form immutably; collect, then record.
        let cross_errors: Vec<(String, String)> =
            self.cross.iter().flat_map(|rule| rule(self)).collect();
        for (name, message) in cross_errors {
            valid = false;
            if let Some(field) = self.get_mut(&name) {
                field.push_error(message);
            }
        }
        for array in &mut self.arrays {
            valid &= array.validate();
        }
        valid
    }

    /// Mark everything touched, validate, and return the values — or the
    /// recorded errors keyed by field name.
    pub fn submit(&mut self) -> Result<Submitted, FormErrors> {
        self.mark_all_touched();
        if self.validate() {
            Ok(Submitted {
                values: self.values(),
                arrays: self
                    .arrays
                    .iter()
                    .map(|array| (array.name().to_string(), array.values()))
                    .collect(),
            })
        } else {
            Err(self.errors())
        }
    }

    /// Every field and array back to its initial value(s), untouched,
    /// errors cleared.
    pub fn reset(&mut self) {
        for field in &mut self.fields {
            field.reset();
        }
        for array in &mut self.arrays {
            array.reset();
        }
    }

    /// Load values as the new initial state (fields not named keep theirs).
    pub fn reset_with(&mut self, values: &FormValues) {
        for field in &mut self.fields {
            if let Some(value) = values.get(field.name()) {
                field.reset_to(value.clone());
            } else {
                field.reset();
            }
        }
        for array in &mut self.arrays {
            array.reset();
        }
    }

    fn typed<T>(&self, name: &str, parse: fn(&str) -> Result<T, String>) -> Result<T, FieldError> {
        match self.get(name) {
            Some(field) => parse(field.value()).map_err(|message| FieldError::new(name, message)),
            None => Err(FieldError::new(name, "Unknown field")),
        }
    }

    /// A field's value as an `i64`, or a field error.
    pub fn get_i64(&self, name: &str) -> Result<i64, FieldError> {
        self.typed(name, parse::parse_i64)
    }

    /// A field's value as a `u64`, or a field error.
    pub fn get_u64(&self, name: &str) -> Result<u64, FieldError> {
        self.typed(name, parse::parse_u64)
    }

    /// A field's value as a finite `f64`, or a field error.
    pub fn get_f64(&self, name: &str) -> Result<f64, FieldError> {
        self.typed(name, parse::parse_f64)
    }

    /// A field's value as a `bool`, or a field error.
    pub fn get_bool(&self, name: &str) -> Result<bool, FieldError> {
        self.typed(name, parse::parse_bool)
    }

    /// A field's value as a [`Date`] (`YYYY-MM-DD`), or a field error.
    pub fn get_date(&self, name: &str) -> Result<Date, FieldError> {
        self.typed(name, parse::parse_date)
    }

    /// Serialize as `application/x-www-form-urlencoded`, in field order.
    /// Unchecked checkboxes are omitted (browser behaviour); checked ones
    /// serialize as `name=true`; array rows repeat the array's key.
    pub fn to_urlencoded(&self) -> String {
        let mut pairs: Vec<(&str, &str)> = Vec::new();
        for field in &self.fields {
            if field.kind() == FieldKind::Checkbox && !field.checked() {
                continue;
            }
            pairs.push((field.name(), field.value()));
        }
        let array_values: Vec<(String, Vec<String>)> = self
            .arrays
            .iter()
            .map(|array| (array.name().to_string(), array.values()))
            .collect();
        for (name, values) in &array_values {
            for value in values {
                pairs.push((name.as_str(), value.as_str()));
            }
        }
        urlencoded::serialize(pairs)
    }

    /// Apply a urlencoded submission (query string or POST body) to the
    /// existing fields. Unknown keys are ignored; for scalar fields the
    /// last repeated value wins; array rows are replaced by all values
    /// under the array's key (a trailing `[]` on the key is accepted);
    /// checkboxes absent from the submission become unchecked, other
    /// absent fields keep their value. Returns how many keys matched a
    /// field or array. Values are set without touching fields; the whole
    /// form revalidates afterwards in [`ValidateMode::OnChange`].
    pub fn apply_urlencoded(&mut self, input: &str) -> Result<usize, DecodeError> {
        let pairs = urlencoded::parse(input)?;
        let mut applied = 0usize;
        let mut seen_checkboxes: Vec<String> = Vec::new();
        // Arrays collect every value, so handle them from the grouped map.
        let mut array_values: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (key, value) in &pairs {
            let bare = key.strip_suffix("[]").unwrap_or(key);
            if self.get_array(bare).is_some() {
                array_values
                    .entry(bare.to_string())
                    .or_default()
                    .push(value.clone());
                applied += 1;
            } else if let Some(field) = self.get_mut(key) {
                if field.kind() == FieldKind::Checkbox {
                    seen_checkboxes.push(key.clone());
                    let checked = parse::parse_bool(value).unwrap_or(true);
                    field.set_value_raw(if checked { "true" } else { "false" }.to_string());
                } else {
                    field.set_value_raw(value.clone());
                }
                applied += 1;
            }
        }
        for (name, values) in array_values {
            if let Some(array) = self.get_array_mut(&name) {
                array.set_values(values);
            }
        }
        for field in &mut self.fields {
            if field.kind() == FieldKind::Checkbox
                && !seen_checkboxes.iter().any(|seen| seen == field.name())
            {
                field.set_value_raw("false".to_string());
            }
        }
        if self.mode == ValidateMode::OnChange {
            self.validate();
        }
        Ok(applied)
    }
}
