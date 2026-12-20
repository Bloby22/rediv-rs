//! One named form field: value, initial value, touched/dirty state,
//! recorded errors and validators.

use crate::parse::{self, Date, FieldError};
use crate::validator::Validator;

/// When validation runs automatically. [`crate::Form::submit`] always
/// validates everything regardless of mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
// Variant names mirror the DOM events that trigger validation.
#[allow(clippy::enum_variant_names)]
pub enum ValidateMode {
    /// Validate on every value change (the default).
    #[default]
    OnChange,
    /// Validate when the field loses focus ([`Field::blur`]).
    OnBlur,
    /// Validate only on submit / explicit `validate()` calls. Recorded
    /// errors are left as they are while the user edits.
    OnSubmit,
}

/// What sort of control a field backs. Only [`FieldKind::Checkbox`] changes
/// behaviour: its value is `"true"`/`"false"`, urlencoded serialization
/// omits it when unchecked (like a browser), and applying a urlencoded
/// submission without its key unchecks it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldKind {
    #[default]
    Text,
    Checkbox,
}

/// A single string-valued field. Usable on its own, or as part of a
/// [`crate::Form`] / [`crate::FieldArray`].
///
/// Two kinds of errors are recorded: validation errors (recomputed by
/// [`Field::validate`]) and manual errors set with [`Field::set_error`]
/// (e.g. from a server response). Manual errors survive revalidation and
/// are cleared when the value changes, on [`Field::clear_errors`] and on
/// [`Field::reset`].
#[derive(Clone, Debug)]
pub struct Field {
    name: String,
    kind: FieldKind,
    value: String,
    initial: String,
    touched: bool,
    errors: Vec<String>,
    manual_errors: Vec<String>,
    validators: Vec<Validator>,
    mode: Option<ValidateMode>,
}

impl Field {
    /// A text field with an initial value.
    pub fn new(name: impl Into<String>, initial: impl Into<String>) -> Self {
        let initial = initial.into();
        Self {
            name: name.into(),
            kind: FieldKind::Text,
            value: initial.clone(),
            initial,
            touched: false,
            errors: Vec::new(),
            manual_errors: Vec::new(),
            validators: Vec::new(),
            mode: None,
        }
    }

    /// A checkbox field; the value is `"true"` or `"false"`.
    pub fn checkbox(name: impl Into<String>, checked: bool) -> Self {
        let mut field = Self::new(name, if checked { "true" } else { "false" });
        field.kind = FieldKind::Checkbox;
        field
    }

    /// Builder: attach a validator.
    pub fn validator(mut self, validator: Validator) -> Self {
        self.validators.push(validator);
        self
    }

    /// Builder: attach several validators.
    pub fn with_validators(mut self, validators: impl IntoIterator<Item = Validator>) -> Self {
        self.validators.extend(validators);
        self
    }

    /// Builder: override the form's [`ValidateMode`] for this field.
    pub fn validate_mode(mut self, mode: ValidateMode) -> Self {
        self.mode = Some(mode);
        self
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn kind(&self) -> FieldKind {
        self.kind
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn initial(&self) -> &str {
        &self.initial
    }

    /// The value differs from the initial value.
    pub fn is_dirty(&self) -> bool {
        self.value != self.initial
    }

    /// The field was blurred, or the form was submitted.
    pub fn touched(&self) -> bool {
        self.touched
    }

    /// All recorded errors, validation errors first, then manual ones.
    pub fn errors(&self) -> Vec<String> {
        self.errors
            .iter()
            .chain(&self.manual_errors)
            .cloned()
            .collect()
    }

    pub fn first_error(&self) -> Option<&str> {
        self.errors
            .first()
            .or_else(|| self.manual_errors.first())
            .map(String::as_str)
    }

    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty() || !self.manual_errors.is_empty()
    }

    /// Errors exist and the field was touched — the usual condition for
    /// showing an error message in the UI.
    pub fn show_errors(&self) -> bool {
        self.touched && self.has_errors()
    }

    /// Fresh check, ignoring recorded errors: every validator passes on the
    /// current value and no manual error is set. Does not mutate.
    pub fn is_valid(&self) -> bool {
        self.manual_errors.is_empty() && self.check().is_empty()
    }

    /// Whether a [`Validator::required`] rule is attached.
    pub fn is_required(&self) -> bool {
        self.validators.iter().any(Validator::is_required)
    }

    pub fn validators(&self) -> &[Validator] {
        &self.validators
    }

    /// Attach another validator after construction.
    pub fn add_validator(&mut self, validator: Validator) {
        self.validators.push(validator);
    }

    /// The mode governing this field standalone (form mode applies when the
    /// field has no override of its own).
    pub fn mode(&self) -> ValidateMode {
        self.mode.unwrap_or_default()
    }

    pub(crate) fn mode_override(&self) -> Option<ValidateMode> {
        self.mode
    }

    /// Set the value. Manual errors are cleared; validation runs when the
    /// effective mode is [`ValidateMode::OnChange`].
    pub fn set_value(&mut self, value: impl Into<String>) {
        self.set_value_with_mode(value, self.mode());
    }

    pub(crate) fn set_value_with_mode(&mut self, value: impl Into<String>, mode: ValidateMode) {
        self.value = value.into();
        self.manual_errors.clear();
        if mode == ValidateMode::OnChange {
            self.validate();
        }
    }

    /// Set the value without clearing manual errors or validating.
    /// Used when applying an external submission wholesale.
    pub(crate) fn set_value_raw(&mut self, value: String) {
        self.value = value;
    }

    /// Checkbox state; `false` for text fields whose value is not a
    /// truthy boolean string.
    pub fn checked(&self) -> bool {
        parse::parse_bool(&self.value).unwrap_or(false)
    }

    pub fn set_checked(&mut self, checked: bool) {
        self.set_value(if checked { "true" } else { "false" });
    }

    /// Mark touched; validates unless the mode is
    /// [`ValidateMode::OnSubmit`].
    pub fn blur(&mut self) {
        self.blur_with_mode(self.mode());
    }

    pub(crate) fn blur_with_mode(&mut self, mode: ValidateMode) {
        self.touched = true;
        if mode != ValidateMode::OnSubmit {
            self.validate();
        }
    }

    pub fn mark_touched(&mut self) {
        self.touched = true;
    }

    /// Run the validators now, replacing recorded validation errors.
    /// Returns whether the field is valid (manual errors included).
    pub fn validate(&mut self) -> bool {
        self.errors = self.check();
        !self.has_errors()
    }

    /// The messages the validators produce for the current value, without
    /// recording them.
    pub fn check(&self) -> Vec<String> {
        self.validators
            .iter()
            .filter_map(|validator| validator.validate(&self.value))
            .collect()
    }

    pub(crate) fn push_error(&mut self, message: String) {
        self.errors.push(message);
    }

    /// Record a manual error (e.g. "already taken" from a server). It
    /// blocks submission until cleared or the value changes.
    pub fn set_error(&mut self, message: impl Into<String>) {
        self.manual_errors.push(message.into());
    }

    /// Clear recorded validation and manual errors.
    pub fn clear_errors(&mut self) {
        self.errors.clear();
        self.manual_errors.clear();
    }

    /// Back to the initial value: untouched, no errors.
    pub fn reset(&mut self) {
        self.value = self.initial.clone();
        self.touched = false;
        self.clear_errors();
    }

    /// Make `value` both the current and the initial value (so the field
    /// is clean), untouched, no errors. For loading a record into a form.
    pub fn reset_to(&mut self, value: impl Into<String>) {
        self.initial = value.into();
        self.reset();
    }

    pub(crate) fn set_name(&mut self, name: String) {
        self.name = name;
    }

    fn typed<T>(&self, parse: fn(&str) -> Result<T, String>) -> Result<T, FieldError> {
        parse(&self.value).map_err(|message| FieldError::new(self.name.clone(), message))
    }

    /// The value as an `i64`, or a field error explaining why not.
    pub fn value_i64(&self) -> Result<i64, FieldError> {
        self.typed(parse::parse_i64)
    }

    /// The value as a `u64`, or a field error.
    pub fn value_u64(&self) -> Result<u64, FieldError> {
        self.typed(parse::parse_u64)
    }

    /// The value as a finite `f64`, or a field error.
    pub fn value_f64(&self) -> Result<f64, FieldError> {
        self.typed(parse::parse_f64)
    }

    /// The value as a `bool`, or a field error.
    pub fn value_bool(&self) -> Result<bool, FieldError> {
        self.typed(parse::parse_bool)
    }

    /// The value as a [`Date`] (`YYYY-MM-DD`), or a field error.
    pub fn value_date(&self) -> Result<Date, FieldError> {
        self.typed(parse::parse_date)
    }
}
