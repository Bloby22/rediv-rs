//! Form controls: [`Input`], [`Textarea`], [`Select`], [`Checkbox`],
//! [`Switch`] and the [`Field`] wrapper that wires label, hint and
//! error text to a control with `aria-describedby` / `aria-invalid`.

use crate::common::{Size, class_if, classes};
use crate::html::ElementSpec;

/// The `type` attribute of an [`Input`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum InputType {
    /// Plain text (the default).
    #[default]
    Text,
    /// Email address.
    Email,
    /// Password.
    Password,
    /// Number.
    Number,
    /// Search box.
    Search,
    /// Telephone number.
    Tel,
    /// URL.
    Url,
    /// Date picker.
    Date,
    /// Time picker.
    Time,
    /// Hidden value.
    Hidden,
}

impl InputType {
    /// The attribute value.
    pub fn as_str(&self) -> &'static str {
        match self {
            InputType::Text => "text",
            InputType::Email => "email",
            InputType::Password => "password",
            InputType::Number => "number",
            InputType::Search => "search",
            InputType::Tel => "tel",
            InputType::Url => "url",
            InputType::Date => "date",
            InputType::Time => "time",
            InputType::Hidden => "hidden",
        }
    }
}

/// Shared wiring for text-like controls, kept private so each control
/// exposes only the options that make sense for it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Control {
    name: Option<String>,
    id: Option<String>,
    disabled: bool,
    required: bool,
    invalid: bool,
    described_by: Vec<String>,
    size: Size,
    extra_class: Option<String>,
}

impl Control {
    fn classes(&self, base: &str) -> String {
        classes(&[
            &format!("{base} {base}-{}", self.size.as_str()),
            class_if(self.invalid, "is-invalid"),
            self.extra_class.as_deref().unwrap_or(""),
        ])
    }

    fn apply(&self, spec: ElementSpec) -> ElementSpec {
        let spec = match &self.name {
            Some(name) => spec.attr("name", name),
            None => spec,
        };
        let spec = match &self.id {
            Some(id) => spec.attr("id", id),
            None => spec,
        };
        spec.bool_attr("disabled", self.disabled)
            .bool_attr("required", self.required)
            .attr_if(self.invalid, "aria-invalid", "true")
            .attr_if(
                !self.described_by.is_empty(),
                "aria-describedby",
                self.described_by.join(" "),
            )
    }
}

/// A text-like input. Invalid state adds the `is-invalid` class and
/// `aria-invalid="true"`; `described_by` ids are joined into
/// `aria-describedby` (see [`Field`] for automatic hint/error wiring).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Input {
    control: Control,
    input_type: InputType,
    value: Option<String>,
    placeholder: Option<String>,
    readonly: bool,
    autocomplete: Option<String>,
    min: Option<String>,
    max: Option<String>,
    step: Option<String>,
}

impl Input {
    /// A text input with no name/id yet.
    pub fn new() -> Input {
        Input::default()
    }

    /// Set the `type` attribute.
    pub fn input_type(mut self, input_type: InputType) -> Input {
        self.input_type = input_type;
        self
    }

    /// Set the `name` attribute (form submission key).
    pub fn name(mut self, name: impl Into<String>) -> Input {
        self.control.name = Some(name.into());
        self
    }

    /// Set the `id` attribute (what a `<label for>` points at).
    pub fn id(mut self, id: impl Into<String>) -> Input {
        self.control.id = Some(id.into());
        self
    }

    /// Set the current value.
    pub fn value(mut self, value: impl Into<String>) -> Input {
        self.value = Some(value.into());
        self
    }

    /// Set the placeholder text.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Input {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Disable the input.
    pub fn disabled(mut self, disabled: bool) -> Input {
        self.control.disabled = disabled;
        self
    }

    /// Make the input read-only.
    pub fn readonly(mut self, readonly: bool) -> Input {
        self.readonly = readonly;
        self
    }

    /// Mark the input required.
    pub fn required(mut self, required: bool) -> Input {
        self.control.required = required;
        self
    }

    /// Mark the input invalid (`is-invalid` + `aria-invalid`).
    pub fn invalid(mut self, invalid: bool) -> Input {
        self.control.invalid = invalid;
        self
    }

    /// Add an id to `aria-describedby` (hint/error element ids).
    pub fn described_by(mut self, id: impl Into<String>) -> Input {
        self.control.described_by.push(id.into());
        self
    }

    /// Set the `autocomplete` attribute (e.g. `"email"`).
    pub fn autocomplete(mut self, autocomplete: impl Into<String>) -> Input {
        self.autocomplete = Some(autocomplete.into());
        self
    }

    /// Set `min` (number/date/time inputs).
    pub fn min(mut self, min: impl Into<String>) -> Input {
        self.min = Some(min.into());
        self
    }

    /// Set `max` (number/date/time inputs).
    pub fn max(mut self, max: impl Into<String>) -> Input {
        self.max = Some(max.into());
        self
    }

    /// Set `step` (number inputs).
    pub fn step(mut self, step: impl Into<String>) -> Input {
        self.step = Some(step.into());
        self
    }

    /// Set the size.
    pub fn size(mut self, size: Size) -> Input {
        self.control.size = size;
        self
    }

    /// Add extra classes.
    pub fn class(mut self, class: impl Into<String>) -> Input {
        self.control.extra_class = Some(class.into());
        self
    }

    /// The current value, if set.
    pub fn value_str(&self) -> Option<&str> {
        self.value.as_deref()
    }

    /// The element description.
    pub fn spec(&self) -> ElementSpec {
        let spec = ElementSpec::new("input")
            .class(self.control.classes("input"))
            .attr("type", self.input_type.as_str());
        let spec = self.control.apply(spec);
        let spec = match &self.value {
            Some(value) => spec.attr("value", value),
            None => spec,
        };
        let spec = match &self.placeholder {
            Some(placeholder) => spec.attr("placeholder", placeholder),
            None => spec,
        };
        let spec = spec.bool_attr("readonly", self.readonly);
        let spec = match &self.autocomplete {
            Some(autocomplete) => spec.attr("autocomplete", autocomplete),
            None => spec,
        };
        let spec = match &self.min {
            Some(min) => spec.attr("min", min),
            None => spec,
        };
        let spec = match &self.max {
            Some(max) => spec.attr("max", max),
            None => spec,
        };
        match &self.step {
            Some(step) => spec.attr("step", step),
            None => spec,
        }
    }

    /// Render to an HTML string.
    pub fn to_html(&self) -> String {
        self.spec().to_html()
    }
}

/// How a [`Textarea`] may be resized by the user.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Resize {
    /// No resizing.
    None,
    /// Vertical only (the default, the usual choice).
    #[default]
    Vertical,
    /// Horizontal only.
    Horizontal,
    /// Both directions.
    Both,
}

impl Resize {
    /// The class-name suffix: `"none"`, `"vertical"`, …
    pub fn as_str(&self) -> &'static str {
        match self {
            Resize::None => "none",
            Resize::Vertical => "vertical",
            Resize::Horizontal => "horizontal",
            Resize::Both => "both",
        }
    }
}

/// A multi-line text input. The value renders as the element's text
/// content, escaped like everything else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Textarea {
    control: Control,
    value: Option<String>,
    placeholder: Option<String>,
    rows: u32,
    cols: Option<u32>,
    maxlength: Option<u32>,
    readonly: bool,
    resize: Resize,
}

impl Default for Textarea {
    fn default() -> Textarea {
        Textarea::new()
    }
}

impl Textarea {
    /// A textarea with 4 rows.
    pub fn new() -> Textarea {
        Textarea {
            control: Control::default(),
            value: None,
            placeholder: None,
            rows: 4,
            cols: None,
            maxlength: None,
            readonly: false,
            resize: Resize::Vertical,
        }
    }

    /// Set the `name` attribute.
    pub fn name(mut self, name: impl Into<String>) -> Textarea {
        self.control.name = Some(name.into());
        self
    }

    /// Set the `id` attribute.
    pub fn id(mut self, id: impl Into<String>) -> Textarea {
        self.control.id = Some(id.into());
        self
    }

    /// Set the current value.
    pub fn value(mut self, value: impl Into<String>) -> Textarea {
        self.value = Some(value.into());
        self
    }

    /// Set the placeholder text.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Textarea {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Set the visible row count.
    pub fn rows(mut self, rows: u32) -> Textarea {
        self.rows = rows;
        self
    }

    /// Set the visible column count.
    pub fn cols(mut self, cols: u32) -> Textarea {
        self.cols = Some(cols);
        self
    }

    /// Set the maximum length in characters.
    pub fn maxlength(mut self, maxlength: u32) -> Textarea {
        self.maxlength = Some(maxlength);
        self
    }

    /// Disable the textarea.
    pub fn disabled(mut self, disabled: bool) -> Textarea {
        self.control.disabled = disabled;
        self
    }

    /// Make the textarea read-only.
    pub fn readonly(mut self, readonly: bool) -> Textarea {
        self.readonly = readonly;
        self
    }

    /// Mark the textarea required.
    pub fn required(mut self, required: bool) -> Textarea {
        self.control.required = required;
        self
    }

    /// Mark the textarea invalid.
    pub fn invalid(mut self, invalid: bool) -> Textarea {
        self.control.invalid = invalid;
        self
    }

    /// Add an id to `aria-describedby`.
    pub fn described_by(mut self, id: impl Into<String>) -> Textarea {
        self.control.described_by.push(id.into());
        self
    }

    /// Set the resize behavior.
    pub fn resize(mut self, resize: Resize) -> Textarea {
        self.resize = resize;
        self
    }

    /// Set the size.
    pub fn size(mut self, size: Size) -> Textarea {
        self.control.size = size;
        self
    }

    /// Add extra classes.
    pub fn class(mut self, class: impl Into<String>) -> Textarea {
        self.control.extra_class = Some(class.into());
        self
    }

    /// The current value, if set.
    pub fn value_str(&self) -> Option<&str> {
        self.value.as_deref()
    }

    /// The element description.
    pub fn spec(&self) -> ElementSpec {
        let spec = ElementSpec::new("textarea")
            .class(format!(
                "{} resize-{}",
                self.control.classes("textarea"),
                self.resize.as_str()
            ))
            .attr("rows", self.rows);
        let spec = self.control.apply(spec);
        let spec = match self.cols {
            Some(cols) => spec.attr("cols", cols),
            None => spec,
        };
        let spec = match self.maxlength {
            Some(maxlength) => spec.attr("maxlength", maxlength),
            None => spec,
        };
        let spec = match &self.placeholder {
            Some(placeholder) => spec.attr("placeholder", placeholder),
            None => spec,
        };
        let spec = spec.bool_attr("readonly", self.readonly);
        match &self.value {
            Some(value) => spec.text(value.clone()),
            None => spec,
        }
    }

    /// Render to an HTML string.
    pub fn to_html(&self) -> String {
        self.spec().to_html()
    }
}

/// One option of a [`Select`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectOption {
    value: String,
    label: String,
    disabled: bool,
}

impl SelectOption {
    /// An option submitting `value`, showing `label`.
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> SelectOption {
        SelectOption {
            value: value.into(),
            label: label.into(),
            disabled: false,
        }
    }

    /// Disable this option.
    pub fn disabled(mut self, disabled: bool) -> SelectOption {
        self.disabled = disabled;
        self
    }

    /// The submitted value.
    pub fn value(&self) -> &str {
        &self.value
    }

    /// The shown label.
    pub fn label(&self) -> &str {
        &self.label
    }
}

/// A dropdown select. With a placeholder and no selection, a disabled
/// empty option is rendered first and selected, the standard
/// "choose one…" pattern.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Select {
    control: Control,
    options: Vec<SelectOption>,
    selected: Option<String>,
    placeholder: Option<String>,
    multiple: bool,
}

impl Select {
    /// An empty select; add options with [`Select::option`].
    pub fn new() -> Select {
        Select::default()
    }

    /// Append one option.
    pub fn option(mut self, option: SelectOption) -> Select {
        self.options.push(option);
        self
    }

    /// Append several options at once.
    pub fn options(mut self, options: impl IntoIterator<Item = SelectOption>) -> Select {
        self.options.extend(options);
        self
    }

    /// Select the option with this value.
    pub fn selected(mut self, value: impl Into<String>) -> Select {
        self.selected = Some(value.into());
        self
    }

    /// Placeholder option shown while nothing is selected.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Select {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Allow selecting several options.
    pub fn multiple(mut self, multiple: bool) -> Select {
        self.multiple = multiple;
        self
    }

    /// Set the `name` attribute.
    pub fn name(mut self, name: impl Into<String>) -> Select {
        self.control.name = Some(name.into());
        self
    }

    /// Set the `id` attribute.
    pub fn id(mut self, id: impl Into<String>) -> Select {
        self.control.id = Some(id.into());
        self
    }

    /// Disable the select.
    pub fn disabled(mut self, disabled: bool) -> Select {
        self.control.disabled = disabled;
        self
    }

    /// Mark the select required.
    pub fn required(mut self, required: bool) -> Select {
        self.control.required = required;
        self
    }

    /// Mark the select invalid.
    pub fn invalid(mut self, invalid: bool) -> Select {
        self.control.invalid = invalid;
        self
    }

    /// Add an id to `aria-describedby`.
    pub fn described_by(mut self, id: impl Into<String>) -> Select {
        self.control.described_by.push(id.into());
        self
    }

    /// Set the size.
    pub fn size(mut self, size: Size) -> Select {
        self.control.size = size;
        self
    }

    /// Add extra classes.
    pub fn class(mut self, class: impl Into<String>) -> Select {
        self.control.extra_class = Some(class.into());
        self
    }

    /// The selected value, if any.
    pub fn selected_value(&self) -> Option<&str> {
        self.selected.as_deref()
    }

    /// The element description.
    pub fn spec(&self) -> ElementSpec {
        let spec = ElementSpec::new("select").class(self.control.classes("select"));
        let spec = self.control.apply(spec);
        let mut spec = spec.bool_attr("multiple", self.multiple);
        if let Some(placeholder) = &self.placeholder {
            spec = spec.child(
                ElementSpec::new("option")
                    .attr("value", "")
                    .bool_attr("disabled", true)
                    .bool_attr("selected", self.selected.is_none())
                    .text(placeholder.clone()),
            );
        }
        for option in &self.options {
            spec = spec.child(
                ElementSpec::new("option")
                    .attr("value", &option.value)
                    .bool_attr("disabled", option.disabled)
                    .bool_attr(
                        "selected",
                        self.selected.as_deref() == Some(option.value.as_str()),
                    )
                    .text(option.label.clone()),
            );
        }
        spec
    }

    /// Render to an HTML string.
    pub fn to_html(&self) -> String {
        self.spec().to_html()
    }
}

/// A checkbox, optionally wrapped in a clickable label. The
/// indeterminate state (some-but-not-all selected) renders
/// `aria-checked="mixed"` plus `data-indeterminate="true"` — the DOM
/// `indeterminate` property itself can only be set from script, which
/// the wasm bridge does not do; see the crate README.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Checkbox {
    name: Option<String>,
    id: Option<String>,
    label: Option<String>,
    checked: bool,
    disabled: bool,
    required: bool,
    indeterminate: bool,
    extra_class: Option<String>,
}

impl Checkbox {
    /// An unchecked checkbox without a label.
    pub fn new() -> Checkbox {
        Checkbox::default()
    }

    /// Wrap in a `<label>` with this text.
    pub fn label(mut self, label: impl Into<String>) -> Checkbox {
        self.label = Some(label.into());
        self
    }

    /// Set the checked state.
    pub fn checked(mut self, checked: bool) -> Checkbox {
        self.checked = checked;
        self
    }

    /// Set the indeterminate (mixed) state.
    pub fn indeterminate(mut self, indeterminate: bool) -> Checkbox {
        self.indeterminate = indeterminate;
        self
    }

    /// Disable the checkbox.
    pub fn disabled(mut self, disabled: bool) -> Checkbox {
        self.disabled = disabled;
        self
    }

    /// Mark the checkbox required.
    pub fn required(mut self, required: bool) -> Checkbox {
        self.required = required;
        self
    }

    /// Set the `name` attribute.
    pub fn name(mut self, name: impl Into<String>) -> Checkbox {
        self.name = Some(name.into());
        self
    }

    /// Set the `id` attribute.
    pub fn id(mut self, id: impl Into<String>) -> Checkbox {
        self.id = Some(id.into());
        self
    }

    /// Add extra classes (on the label wrapper, or the input itself
    /// when there is no label).
    pub fn class(mut self, class: impl Into<String>) -> Checkbox {
        self.extra_class = Some(class.into());
        self
    }

    /// Whether the checkbox is checked.
    pub fn is_checked(&self) -> bool {
        self.checked
    }

    /// The label text, if any.
    pub fn label_str(&self) -> Option<&str> {
        self.label.as_deref()
    }

    /// Just the `<input type="checkbox">` element, without the label
    /// wrapper — what the wasm bridge attaches its change handler to.
    pub fn input_spec(&self) -> ElementSpec {
        self.input_spec_with_class(None)
    }

    fn input_spec_with_class(&self, extra_class: Option<&str>) -> ElementSpec {
        let spec = ElementSpec::new("input")
            .class(classes(&["checkbox-input", extra_class.unwrap_or("")]))
            .attr("type", "checkbox");
        let spec = match &self.name {
            Some(name) => spec.attr("name", name),
            None => spec,
        };
        let spec = match &self.id {
            Some(id) => spec.attr("id", id),
            None => spec,
        };
        spec.bool_attr("checked", self.checked)
            .bool_attr("disabled", self.disabled)
            .bool_attr("required", self.required)
            .attr_if(self.indeterminate, "aria-checked", "mixed")
            .attr_if(self.indeterminate, "data-indeterminate", "true")
    }

    /// The element description (label-wrapped when a label is set).
    pub fn spec(&self) -> ElementSpec {
        match &self.label {
            Some(label) => ElementSpec::new("label")
                .class(classes(&[
                    "checkbox",
                    self.extra_class.as_deref().unwrap_or(""),
                ]))
                .child(self.input_spec())
                .child(
                    ElementSpec::new("span")
                        .class("checkbox-label")
                        .text(label.clone()),
                ),
            None => self.input_spec_with_class(self.extra_class.as_deref()),
        }
    }

    /// Render to an HTML string.
    pub fn to_html(&self) -> String {
        self.spec().to_html()
    }
}

/// An on/off switch: a `button` with `role="switch"` and
/// `aria-checked`, per the ARIA switch pattern. Toggling is the
/// caller's state change; the wasm bridge reports the new value.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Switch {
    label: Option<String>,
    checked: bool,
    disabled: bool,
    id: Option<String>,
    extra_class: Option<String>,
}

impl Switch {
    /// An off switch without a label.
    pub fn new() -> Switch {
        Switch::default()
    }

    /// Visible label text next to the track (also the accessible name).
    pub fn label(mut self, label: impl Into<String>) -> Switch {
        self.label = Some(label.into());
        self
    }

    /// Set the on/off state.
    pub fn checked(mut self, checked: bool) -> Switch {
        self.checked = checked;
        self
    }

    /// Disable the switch.
    pub fn disabled(mut self, disabled: bool) -> Switch {
        self.disabled = disabled;
        self
    }

    /// Set the `id` attribute.
    pub fn id(mut self, id: impl Into<String>) -> Switch {
        self.id = Some(id.into());
        self
    }

    /// Add extra classes.
    pub fn class(mut self, class: impl Into<String>) -> Switch {
        self.extra_class = Some(class.into());
        self
    }

    /// Whether the switch is on.
    pub fn is_checked(&self) -> bool {
        self.checked
    }

    /// The element description.
    pub fn spec(&self) -> ElementSpec {
        let spec = ElementSpec::new("button")
            .class(classes(&[
                "switch",
                if self.checked { "is-on" } else { "is-off" },
                self.extra_class.as_deref().unwrap_or(""),
            ]))
            .attr("type", "button")
            .attr("role", "switch")
            .attr("aria-checked", if self.checked { "true" } else { "false" })
            .bool_attr("disabled", self.disabled);
        let spec = match &self.id {
            Some(id) => spec.attr("id", id),
            None => spec,
        };
        let spec = spec.child(
            ElementSpec::new("span")
                .class("switch-track")
                .attr("aria-hidden", "true")
                .child(ElementSpec::new("span").class("switch-thumb")),
        );
        match &self.label {
            Some(label) => spec.child(
                ElementSpec::new("span")
                    .class("switch-label")
                    .text(label.clone()),
            ),
            None => spec,
        }
    }

    /// Render to an HTML string.
    pub fn to_html(&self) -> String {
        self.spec().to_html()
    }
}

/// A labelled form field: label, control, optional hint and error,
/// wired together for assistive technology. The control spec is
/// amended in place — it gains `aria-describedby` pointing at the
/// hint/error ids and `aria-invalid="true"` while an error is shown,
/// merged with any `aria-describedby` it already had.
///
/// The control should carry `id` equal to the field id so the label's
/// `for` attribute lands on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    id: String,
    label: String,
    control: ElementSpec,
    hint: Option<String>,
    error: Option<String>,
    required: bool,
    extra_class: Option<String>,
}

impl Field {
    /// A field with this id (used for the label `for` and the
    /// hint/error ids), label text and control element.
    pub fn new(id: impl Into<String>, label: impl Into<String>, control: ElementSpec) -> Field {
        Field {
            id: id.into(),
            label: label.into(),
            control,
            hint: None,
            error: None,
            required: false,
            extra_class: None,
        }
    }

    /// Add hint text under the control.
    pub fn hint(mut self, hint: impl Into<String>) -> Field {
        self.hint = Some(hint.into());
        self
    }

    /// Show an error message under the control (also marks the
    /// control invalid).
    pub fn error(mut self, error: impl Into<String>) -> Field {
        self.error = Some(error.into());
        self
    }

    /// Show the required asterisk next to the label. (Mark the
    /// control itself `required` too — this only draws the marker.)
    pub fn required(mut self, required: bool) -> Field {
        self.required = required;
        self
    }

    /// Add extra classes.
    pub fn class(mut self, class: impl Into<String>) -> Field {
        self.extra_class = Some(class.into());
        self
    }

    /// The id the hint element will get: `"{id}-hint"`.
    pub fn hint_id(&self) -> String {
        format!("{}-hint", self.id)
    }

    /// The id the error element will get: `"{id}-error"`.
    pub fn error_id(&self) -> String {
        format!("{}-error", self.id)
    }

    /// The element description.
    pub fn spec(&self) -> ElementSpec {
        // Amend the control: merge described-by ids, flag invalid.
        let mut control = self.control.clone();
        let mut described_by: Vec<String> = control
            .attr_value("aria-describedby")
            .flatten()
            .map(|existing| existing.split_whitespace().map(str::to_string).collect())
            .unwrap_or_default();
        if self.hint.is_some() && !described_by.contains(&self.hint_id()) {
            described_by.push(self.hint_id());
        }
        if self.error.is_some() && !described_by.contains(&self.error_id()) {
            described_by.push(self.error_id());
        }
        if !described_by.is_empty() {
            control = control.attr("aria-describedby", described_by.join(" "));
        }
        if self.error.is_some() {
            control = control.attr("aria-invalid", "true");
        }

        let mut label = ElementSpec::new("label")
            .class("field-label")
            .attr("for", &self.id)
            .text(self.label.clone());
        if self.required {
            label = label.child(
                ElementSpec::new("span")
                    .class("field-required")
                    .attr("aria-hidden", "true")
                    .text(" *"),
            );
        }
        let mut spec = ElementSpec::new("div")
            .class(classes(&[
                "field",
                self.extra_class.as_deref().unwrap_or(""),
            ]))
            .child(label)
            .child(control);
        if let Some(hint) = &self.hint {
            spec = spec.child(
                ElementSpec::new("p")
                    .class("field-hint")
                    .attr("id", self.hint_id())
                    .text(hint.clone()),
            );
        }
        if let Some(error) = &self.error {
            spec = spec.child(
                ElementSpec::new("p")
                    .class("field-error")
                    .attr("id", self.error_id())
                    .attr("role", "alert")
                    .text(error.clone()),
            );
        }
        spec
    }

    /// Render to an HTML string.
    pub fn to_html(&self) -> String {
        self.spec().to_html()
    }
}
