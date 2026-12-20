//! Display components: [`Button`], [`Badge`], [`Alert`], [`Card`],
//! [`Avatar`], [`Progress`], [`Spinner`], [`Skeleton`] and [`Divider`].
//!
//! Each is a plain builder struct. [`Button::spec`] (and friends) turn
//! it into an [`ElementSpec`] — render that to HTML anywhere, or hand
//! the builder to the wasm `web` module for a runtime `Node`.

use crate::common::{Size, Variant, class_if, classes};
use crate::html::ElementSpec;
use crate::theme::Color;

/// The `type` attribute of a [`Button`]. Defaults to `button` so a
/// button inside a form never submits it by accident.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonType {
    /// A plain button (the default).
    #[default]
    Button,
    /// Submits the enclosing form.
    Submit,
    /// Resets the enclosing form.
    Reset,
}

impl ButtonType {
    /// The attribute value: `"button"`, `"submit"` or `"reset"`.
    pub fn as_str(&self) -> &'static str {
        match self {
            ButtonType::Button => "button",
            ButtonType::Submit => "submit",
            ButtonType::Reset => "reset",
        }
    }
}

/// The class string for a button of this variant and size, e.g.
/// `"btn btn-danger btn-lg"`. The same naming spirit as utility-class
/// libraries, but semantic and standalone — no Tailwind required.
pub fn button_classes(variant: Variant, size: Size) -> String {
    format!("btn btn-{} btn-{}", variant.as_str(), size.as_str())
}

/// A button. Loading state disables the button, sets `aria-busy` and
/// shows a spinner before the label, so double-submits are impossible
/// while an action is in flight.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Button {
    label: String,
    variant: Variant,
    size: Size,
    button_type: ButtonType,
    disabled: bool,
    loading: bool,
    full_width: bool,
    id: Option<String>,
    aria_label: Option<String>,
    extra_class: Option<String>,
}

impl Button {
    /// A primary, medium, `type="button"` button with this label.
    pub fn new(label: impl Into<String>) -> Button {
        Button {
            label: label.into(),
            variant: Variant::Primary,
            size: Size::Md,
            button_type: ButtonType::Button,
            disabled: false,
            loading: false,
            full_width: false,
            id: None,
            aria_label: None,
            extra_class: None,
        }
    }

    /// Set the semantic variant.
    pub fn variant(mut self, variant: Variant) -> Button {
        self.variant = variant;
        self
    }

    /// Set the size.
    pub fn size(mut self, size: Size) -> Button {
        self.size = size;
        self
    }

    /// Set the `type` attribute.
    pub fn button_type(mut self, button_type: ButtonType) -> Button {
        self.button_type = button_type;
        self
    }

    /// Disable the button.
    pub fn disabled(mut self, disabled: bool) -> Button {
        self.disabled = disabled;
        self
    }

    /// Show the loading state (spinner + `aria-busy`, also disabled).
    pub fn loading(mut self, loading: bool) -> Button {
        self.loading = loading;
        self
    }

    /// Stretch to the full width of the container.
    pub fn full_width(mut self, full_width: bool) -> Button {
        self.full_width = full_width;
        self
    }

    /// Set the `id` attribute.
    pub fn id(mut self, id: impl Into<String>) -> Button {
        self.id = Some(id.into());
        self
    }

    /// Set `aria-label`, for icon-only or ambiguous labels.
    pub fn aria_label(mut self, aria_label: impl Into<String>) -> Button {
        self.aria_label = Some(aria_label.into());
        self
    }

    /// Add extra classes after the component's own.
    pub fn class(mut self, class: impl Into<String>) -> Button {
        self.extra_class = Some(class.into());
        self
    }

    /// The label text.
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Whether the rendered button is disabled — explicitly, or
    /// because it is loading.
    pub fn is_disabled(&self) -> bool {
        self.disabled || self.loading
    }

    /// The full class string.
    pub fn classes(&self) -> String {
        classes(&[
            &button_classes(self.variant, self.size),
            class_if(self.full_width, "btn-block"),
            class_if(self.loading, "is-loading"),
            self.extra_class.as_deref().unwrap_or(""),
        ])
    }

    /// The element description.
    pub fn spec(&self) -> ElementSpec {
        let spec = ElementSpec::new("button")
            .class(self.classes())
            .attr("type", self.button_type.as_str())
            .bool_attr("disabled", self.is_disabled())
            .attr_if(self.loading, "aria-busy", "true");
        let spec = match &self.id {
            Some(id) => spec.attr("id", id),
            None => spec,
        };
        let spec = match &self.aria_label {
            Some(aria_label) => spec.attr("aria-label", aria_label),
            None => spec,
        };
        if self.loading {
            spec.child(
                ElementSpec::new("span")
                    .class("spinner spinner-sm")
                    .attr("aria-hidden", "true"),
            )
            .child(
                ElementSpec::new("span")
                    .class("btn-label")
                    .text(self.label.clone()),
            )
        } else {
            spec.text(self.label.clone())
        }
    }

    /// Render to an HTML string.
    pub fn to_html(&self) -> String {
        self.spec().to_html()
    }
}

/// A small status label, e.g. "New", "Beta", "3 failed".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Badge {
    label: String,
    variant: Variant,
    size: Size,
    pill: bool,
    dot: bool,
    extra_class: Option<String>,
}

impl Badge {
    /// A neutral, small, pill-shaped badge.
    pub fn new(label: impl Into<String>) -> Badge {
        Badge {
            label: label.into(),
            variant: Variant::Neutral,
            size: Size::Sm,
            pill: true,
            dot: false,
            extra_class: None,
        }
    }

    /// Set the semantic variant.
    pub fn variant(mut self, variant: Variant) -> Badge {
        self.variant = variant;
        self
    }

    /// Set the size.
    pub fn size(mut self, size: Size) -> Badge {
        self.size = size;
        self
    }

    /// Fully rounded (`true`, the default) or slightly rounded.
    pub fn pill(mut self, pill: bool) -> Badge {
        self.pill = pill;
        self
    }

    /// Show a status dot before the label.
    pub fn dot(mut self, dot: bool) -> Badge {
        self.dot = dot;
        self
    }

    /// Add extra classes.
    pub fn class(mut self, class: impl Into<String>) -> Badge {
        self.extra_class = Some(class.into());
        self
    }

    /// The element description.
    pub fn spec(&self) -> ElementSpec {
        let spec = ElementSpec::new("span").class(classes(&[
            &format!(
                "badge badge-{} badge-{}",
                self.variant.as_str(),
                self.size.as_str()
            ),
            class_if(self.pill, "badge-pill"),
            self.extra_class.as_deref().unwrap_or(""),
        ]));
        let spec = spec.child_if(
            self.dot,
            ElementSpec::new("span")
                .class("badge-dot")
                .attr("aria-hidden", "true"),
        );
        spec.text(self.label.clone())
    }

    /// Render to an HTML string.
    pub fn to_html(&self) -> String {
        self.spec().to_html()
    }
}

/// The kind of an [`Alert`] (and, by mapping, a toast): drives the
/// accent color, icon and ARIA role.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AlertKind {
    /// Neutral information (`role="status"`).
    #[default]
    Info,
    /// Something worked (`role="status"`).
    Success,
    /// Caution (`role="alert"`).
    Warning,
    /// An error (`role="alert"`).
    Danger,
}

impl AlertKind {
    /// The class-name suffix: `"info"`, `"success"`, …
    pub fn as_str(&self) -> &'static str {
        match self {
            AlertKind::Info => "info",
            AlertKind::Success => "success",
            AlertKind::Warning => "warning",
            AlertKind::Danger => "danger",
        }
    }

    /// The matching semantic variant.
    pub fn variant(&self) -> Variant {
        match self {
            AlertKind::Info => Variant::Primary,
            AlertKind::Success => Variant::Success,
            AlertKind::Warning => Variant::Warning,
            AlertKind::Danger => Variant::Danger,
        }
    }

    /// The ARIA role: assertive `alert` for warning/danger, polite
    /// `status` otherwise.
    pub fn role(&self) -> &'static str {
        match self {
            AlertKind::Warning | AlertKind::Danger => "alert",
            AlertKind::Info | AlertKind::Success => "status",
        }
    }

    /// The decorative icon character (rendered `aria-hidden`).
    pub fn icon(&self) -> &'static str {
        match self {
            AlertKind::Info => "ℹ",
            AlertKind::Success => "✓",
            AlertKind::Warning => "⚠",
            AlertKind::Danger => "✕",
        }
    }
}

/// An inline message box with an optional title and dismiss button.
/// The dismiss button is rendered with class `alert-close`; wiring it
/// up is the caller's job natively, or `web::alert`'s on wasm32.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Alert {
    kind: AlertKind,
    title: Option<String>,
    message: String,
    dismissible: bool,
    extra_class: Option<String>,
}

impl Alert {
    /// An info alert with this message.
    pub fn new(message: impl Into<String>) -> Alert {
        Alert {
            kind: AlertKind::Info,
            title: None,
            message: message.into(),
            dismissible: false,
            extra_class: None,
        }
    }

    /// Set the kind.
    pub fn kind(mut self, kind: AlertKind) -> Alert {
        self.kind = kind;
        self
    }

    /// Add a bold title line above the message.
    pub fn title(mut self, title: impl Into<String>) -> Alert {
        self.title = Some(title.into());
        self
    }

    /// Render a dismiss (×) button.
    pub fn dismissible(mut self, dismissible: bool) -> Alert {
        self.dismissible = dismissible;
        self
    }

    /// Add extra classes.
    pub fn class(mut self, class: impl Into<String>) -> Alert {
        self.extra_class = Some(class.into());
        self
    }

    /// The element description.
    pub fn spec(&self) -> ElementSpec {
        let mut body = ElementSpec::new("div").class("alert-body");
        if let Some(title) = &self.title {
            body = body.child(
                ElementSpec::new("p")
                    .class("alert-title")
                    .text(title.clone()),
            );
        }
        body = body.child(
            ElementSpec::new("p")
                .class("alert-message")
                .text(self.message.clone()),
        );
        ElementSpec::new("div")
            .class(classes(&[
                &format!("alert alert-{}", self.kind.as_str()),
                self.extra_class.as_deref().unwrap_or(""),
            ]))
            .attr("role", self.kind.role())
            .child(
                ElementSpec::new("span")
                    .class("alert-icon")
                    .attr("aria-hidden", "true")
                    .text(self.kind.icon()),
            )
            .child(body)
            .child_if(
                self.dismissible,
                ElementSpec::new("button")
                    .class("alert-close")
                    .attr("type", "button")
                    .attr("aria-label", "Dismiss")
                    .text("×"),
            )
    }

    /// Render to an HTML string.
    pub fn to_html(&self) -> String {
        self.spec().to_html()
    }
}

/// A bordered surface with optional header (title/subtitle), body text
/// and footer. Sections that are not set are not rendered.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Card {
    title: Option<String>,
    subtitle: Option<String>,
    body: Option<String>,
    footer: Option<String>,
    elevated: bool,
    extra_class: Option<String>,
}

impl Card {
    /// An empty card; add sections with the builder methods.
    pub fn new() -> Card {
        Card::default()
    }

    /// Set the header title.
    pub fn title(mut self, title: impl Into<String>) -> Card {
        self.title = Some(title.into());
        self
    }

    /// Set the header subtitle (rendered under the title).
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Card {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Set the body text.
    pub fn body(mut self, body: impl Into<String>) -> Card {
        self.body = Some(body.into());
        self
    }

    /// Set the footer text.
    pub fn footer(mut self, footer: impl Into<String>) -> Card {
        self.footer = Some(footer.into());
        self
    }

    /// Drop the border for a drop shadow instead.
    pub fn elevated(mut self, elevated: bool) -> Card {
        self.elevated = elevated;
        self
    }

    /// Add extra classes.
    pub fn class(mut self, class: impl Into<String>) -> Card {
        self.extra_class = Some(class.into());
        self
    }

    /// The element description.
    pub fn spec(&self) -> ElementSpec {
        let mut spec = ElementSpec::new("div").class(classes(&[
            "card",
            class_if(self.elevated, "card-elevated"),
            self.extra_class.as_deref().unwrap_or(""),
        ]));
        if self.title.is_some() || self.subtitle.is_some() {
            let mut header = ElementSpec::new("div").class("card-header");
            if let Some(title) = &self.title {
                header = header.child(
                    ElementSpec::new("h3")
                        .class("card-title")
                        .text(title.clone()),
                );
            }
            if let Some(subtitle) = &self.subtitle {
                header = header.child(
                    ElementSpec::new("p")
                        .class("card-subtitle")
                        .text(subtitle.clone()),
                );
            }
            spec = spec.child(header);
        }
        if let Some(body) = &self.body {
            spec = spec.child(
                ElementSpec::new("div")
                    .class("card-body")
                    .text(body.clone()),
            );
        }
        if let Some(footer) = &self.footer {
            spec = spec.child(
                ElementSpec::new("div")
                    .class("card-footer")
                    .text(footer.clone()),
            );
        }
        spec
    }

    /// Render to an HTML string.
    pub fn to_html(&self) -> String {
        self.spec().to_html()
    }
}

/// The initials shown by an [`Avatar`] fallback: first letter of the
/// first word plus first letter of the last word, uppercased. A single
/// word gives one letter; an empty name gives `"?"`.
pub fn avatar_initials(name: &str) -> String {
    let mut words = name.split_whitespace();
    let first = words.next();
    let last = words.last();
    let initial = |word: &str| {
        word.chars()
            .next()
            .map(|ch| ch.to_uppercase().collect::<String>())
    };
    match (first, last) {
        (Some(first), Some(last)) => format!(
            "{}{}",
            initial(first).unwrap_or_default(),
            initial(last).unwrap_or_default()
        ),
        (Some(first), None) => initial(first).unwrap_or_else(|| "?".to_string()),
        _ => "?".to_string(),
    }
}

/// The deterministic fallback background color for a name: the same
/// name always gets the same color from a fixed palette (FNV-1a hash),
/// so avatars are stable across renders and sessions without storing
/// anything.
pub fn avatar_color(name: &str) -> Color {
    const PALETTE: [&str; 8] = [
        "#2563eb", "#7c3aed", "#db2777", "#dc2626", "#ea580c", "#16a34a", "#0891b2", "#4f46e5",
    ];
    let mut hash: u32 = 0x811c_9dc5;
    for byte in name.bytes() {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    Color::from_hex(PALETTE[(hash as usize) % PALETTE.len()]).expect("palette hex is valid")
}

/// A user avatar: the image when `src` is set, otherwise initials on a
/// deterministic color derived from the name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Avatar {
    name: String,
    src: Option<String>,
    size: Size,
    square: bool,
    extra_class: Option<String>,
}

impl Avatar {
    /// An initials avatar for this name.
    pub fn new(name: impl Into<String>) -> Avatar {
        Avatar {
            name: name.into(),
            src: None,
            size: Size::Md,
            square: false,
            extra_class: None,
        }
    }

    /// Show this image instead of initials (the name stays the
    /// accessible label).
    pub fn src(mut self, src: impl Into<String>) -> Avatar {
        self.src = Some(src.into());
        self
    }

    /// Set the size.
    pub fn size(mut self, size: Size) -> Avatar {
        self.size = size;
        self
    }

    /// Rounded square instead of a circle.
    pub fn square(mut self, square: bool) -> Avatar {
        self.square = square;
        self
    }

    /// Add extra classes.
    pub fn class(mut self, class: impl Into<String>) -> Avatar {
        self.extra_class = Some(class.into());
        self
    }

    /// The element description.
    pub fn spec(&self) -> ElementSpec {
        let label = if self.name.trim().is_empty() {
            "Avatar".to_string()
        } else {
            self.name.clone()
        };
        let spec = ElementSpec::new("span")
            .class(classes(&[
                &format!("avatar avatar-{}", self.size.as_str()),
                if self.square {
                    "avatar-square"
                } else {
                    "avatar-circle"
                },
                self.extra_class.as_deref().unwrap_or(""),
            ]))
            .attr("role", "img")
            .attr("aria-label", label);
        match &self.src {
            Some(src) => spec.child(
                ElementSpec::new("img")
                    .class("avatar-img")
                    .attr("src", src)
                    .attr("alt", ""),
            ),
            None => {
                let background = avatar_color(&self.name);
                spec.attr(
                    "style",
                    format!(
                        "background-color:{};color:{}",
                        background.to_hex(),
                        background.readable_text().to_hex()
                    ),
                )
                .child(
                    ElementSpec::new("span")
                        .class("avatar-initials")
                        .attr("aria-hidden", "true")
                        .text(avatar_initials(&self.name)),
                )
            }
        }
    }

    /// Render to an HTML string.
    pub fn to_html(&self) -> String {
        self.spec().to_html()
    }
}

/// Format a number without a trailing `.0` (`100`, `42.5`).
pub(crate) fn format_number(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

/// A progress bar. The value is clamped into `0..=max`; the
/// indeterminate form (unknown duration) omits `aria-valuenow` and
/// animates instead.
#[derive(Clone, Debug, PartialEq)]
pub struct Progress {
    value: f64,
    max: f64,
    variant: Variant,
    label: Option<String>,
    indeterminate: bool,
    show_value: bool,
    extra_class: Option<String>,
}

impl Progress {
    /// A determinate bar at `value` out of 100.
    pub fn new(value: f64) -> Progress {
        Progress {
            value,
            max: 100.0,
            variant: Variant::Primary,
            label: None,
            indeterminate: false,
            show_value: false,
            extra_class: None,
        }
    }

    /// An indeterminate bar (work of unknown duration).
    pub fn indeterminate() -> Progress {
        let mut progress = Progress::new(0.0);
        progress.indeterminate = true;
        progress
    }

    /// Set the maximum (default 100). A non-positive max renders as 0%.
    pub fn max(mut self, max: f64) -> Progress {
        self.max = max;
        self
    }

    /// Set the bar color variant.
    pub fn variant(mut self, variant: Variant) -> Progress {
        self.variant = variant;
        self
    }

    /// Set the accessible label (e.g. `"Uploading photo"`).
    pub fn label(mut self, label: impl Into<String>) -> Progress {
        self.label = Some(label.into());
        self
    }

    /// Show the percentage as text inside the track.
    pub fn show_value(mut self, show_value: bool) -> Progress {
        self.show_value = show_value;
        self
    }

    /// Add extra classes.
    pub fn class(mut self, class: impl Into<String>) -> Progress {
        self.extra_class = Some(class.into());
        self
    }

    /// The clamped percentage, 0–100.
    pub fn percent(&self) -> f64 {
        if self.max <= 0.0 || !self.value.is_finite() {
            return 0.0;
        }
        (self.value / self.max * 100.0).clamp(0.0, 100.0)
    }

    /// The value clamped into `0..=max`, as reported to ARIA.
    pub fn clamped_value(&self) -> f64 {
        if self.max <= 0.0 || !self.value.is_finite() {
            return 0.0;
        }
        self.value.clamp(0.0, self.max)
    }

    /// The element description.
    pub fn spec(&self) -> ElementSpec {
        let mut bar = ElementSpec::new("div").class(classes(&[
            &format!("progress-bar progress-{}", self.variant.as_str()),
            class_if(self.indeterminate, "is-indeterminate"),
        ]));
        if !self.indeterminate {
            bar = bar.attr("style", format!("width:{:.0}%", self.percent()));
        }
        let spec = ElementSpec::new("div")
            .class(classes(&[
                "progress",
                self.extra_class.as_deref().unwrap_or(""),
            ]))
            .attr("role", "progressbar")
            .attr("aria-valuemin", "0")
            .attr("aria-valuemax", format_number(self.max.max(0.0)));
        let spec = if self.indeterminate {
            spec
        } else {
            spec.attr("aria-valuenow", format_number(self.clamped_value()))
        };
        let spec = match &self.label {
            Some(label) => spec.attr("aria-label", label),
            None => spec,
        };
        let spec = spec.child(bar);
        if self.show_value && !self.indeterminate {
            spec.child(
                ElementSpec::new("span")
                    .class("progress-value")
                    .text(format!("{:.0}%", self.percent())),
            )
        } else {
            spec
        }
    }

    /// Render to an HTML string.
    pub fn to_html(&self) -> String {
        self.spec().to_html()
    }
}

/// A loading spinner with an accessible status label.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spinner {
    size: Size,
    label: String,
    extra_class: Option<String>,
}

impl Default for Spinner {
    fn default() -> Spinner {
        Spinner::new()
    }
}

impl Spinner {
    /// A medium spinner labelled "Loading".
    pub fn new() -> Spinner {
        Spinner {
            size: Size::Md,
            label: "Loading".to_string(),
            extra_class: None,
        }
    }

    /// Set the size.
    pub fn size(mut self, size: Size) -> Spinner {
        self.size = size;
        self
    }

    /// Set the accessible label.
    pub fn label(mut self, label: impl Into<String>) -> Spinner {
        self.label = label.into();
        self
    }

    /// Add extra classes.
    pub fn class(mut self, class: impl Into<String>) -> Spinner {
        self.extra_class = Some(class.into());
        self
    }

    /// The element description.
    pub fn spec(&self) -> ElementSpec {
        ElementSpec::new("span")
            .class(classes(&[
                "spinner-wrap",
                self.extra_class.as_deref().unwrap_or(""),
            ]))
            .attr("role", "status")
            .attr("aria-label", &self.label)
            .child(
                ElementSpec::new("span")
                    .class(format!("spinner spinner-{}", self.size.as_str()))
                    .attr("aria-hidden", "true"),
            )
            .child(
                ElementSpec::new("span")
                    .class("visually-hidden")
                    .text(self.label.clone()),
            )
    }

    /// Render to an HTML string.
    pub fn to_html(&self) -> String {
        self.spec().to_html()
    }
}

/// The shape of a [`Skeleton`] placeholder.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SkeletonKind {
    /// One or more text lines (the default).
    #[default]
    Text,
    /// A circle, e.g. for an avatar.
    Circle,
    /// A rectangle, e.g. for an image or card.
    Rect,
}

impl SkeletonKind {
    /// The class-name suffix: `"text"`, `"circle"` or `"rect"`.
    pub fn as_str(&self) -> &'static str {
        match self {
            SkeletonKind::Text => "text",
            SkeletonKind::Circle => "circle",
            SkeletonKind::Rect => "rect",
        }
    }
}

/// A pulsing placeholder shown while content loads. Always
/// `aria-hidden` — pair it with a [`Spinner`] or status text for
/// assistive technology.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Skeleton {
    kind: SkeletonKind,
    lines: usize,
    width: Option<String>,
    height: Option<String>,
    extra_class: Option<String>,
}

impl Default for Skeleton {
    fn default() -> Skeleton {
        Skeleton::new()
    }
}

impl Skeleton {
    /// A single text line.
    pub fn new() -> Skeleton {
        Skeleton {
            kind: SkeletonKind::Text,
            lines: 1,
            width: None,
            height: None,
            extra_class: None,
        }
    }

    /// A paragraph of `lines` text lines; the last one is shorter, like
    /// real text. `lines` is clamped to at least 1.
    pub fn text(lines: usize) -> Skeleton {
        let mut skeleton = Skeleton::new();
        skeleton.lines = lines.max(1);
        skeleton
    }

    /// A circular placeholder.
    pub fn circle() -> Skeleton {
        let mut skeleton = Skeleton::new();
        skeleton.kind = SkeletonKind::Circle;
        skeleton
    }

    /// A rectangular placeholder.
    pub fn rect() -> Skeleton {
        let mut skeleton = Skeleton::new();
        skeleton.kind = SkeletonKind::Rect;
        skeleton
    }

    /// Set an explicit CSS width (e.g. `"12rem"`).
    pub fn width(mut self, width: impl Into<String>) -> Skeleton {
        self.width = Some(width.into());
        self
    }

    /// Set an explicit CSS height (e.g. `"8rem"`).
    pub fn height(mut self, height: impl Into<String>) -> Skeleton {
        self.height = Some(height.into());
        self
    }

    /// Add extra classes.
    pub fn class(mut self, class: impl Into<String>) -> Skeleton {
        self.extra_class = Some(class.into());
        self
    }

    fn style(&self) -> Option<String> {
        let mut parts = Vec::new();
        if let Some(width) = &self.width {
            parts.push(format!("width:{width}"));
        }
        if let Some(height) = &self.height {
            parts.push(format!("height:{height}"));
        }
        if parts.is_empty() {
            None
        } else {
            Some(parts.join(";"))
        }
    }

    /// The element description.
    pub fn spec(&self) -> ElementSpec {
        if self.kind == SkeletonKind::Text && self.lines > 1 {
            let mut container = ElementSpec::new("div")
                .class(classes(&[
                    "skeleton-lines",
                    self.extra_class.as_deref().unwrap_or(""),
                ]))
                .attr("aria-hidden", "true");
            for line in 0..self.lines {
                let last = line + 1 == self.lines;
                container = container.child(ElementSpec::new("div").class(classes(&[
                    "skeleton skeleton-text",
                    class_if(last, "skeleton-line-short"),
                ])));
            }
            return container;
        }
        let spec = ElementSpec::new("div")
            .class(classes(&[
                &format!("skeleton skeleton-{}", self.kind.as_str()),
                self.extra_class.as_deref().unwrap_or(""),
            ]))
            .attr("aria-hidden", "true");
        match self.style() {
            Some(style) => spec.attr("style", style),
            None => spec,
        }
    }

    /// Render to an HTML string.
    pub fn to_html(&self) -> String {
        self.spec().to_html()
    }
}

/// Divider orientation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Orientation {
    /// A horizontal rule between stacked content (the default).
    #[default]
    Horizontal,
    /// A vertical rule between side-by-side content.
    Vertical,
}

impl Orientation {
    /// `"horizontal"` or `"vertical"`, for `aria-orientation`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Orientation::Horizontal => "horizontal",
            Orientation::Vertical => "vertical",
        }
    }
}

/// A separator line, optionally with a centered label ("or").
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Divider {
    orientation: Orientation,
    label: Option<String>,
    extra_class: Option<String>,
}

impl Divider {
    /// A horizontal divider without a label.
    pub fn new() -> Divider {
        Divider::default()
    }

    /// A vertical divider.
    pub fn vertical() -> Divider {
        let mut divider = Divider::new();
        divider.orientation = Orientation::Vertical;
        divider
    }

    /// Set the orientation.
    pub fn orientation(mut self, orientation: Orientation) -> Divider {
        self.orientation = orientation;
        self
    }

    /// Add a centered label (horizontal dividers only; ignored
    /// visually on vertical ones but still rendered for AT).
    pub fn label(mut self, label: impl Into<String>) -> Divider {
        self.label = Some(label.into());
        self
    }

    /// Add extra classes.
    pub fn class(mut self, class: impl Into<String>) -> Divider {
        self.extra_class = Some(class.into());
        self
    }

    /// The element description.
    pub fn spec(&self) -> ElementSpec {
        let spec = ElementSpec::new("div")
            .class(classes(&[
                &format!("divider divider-{}", self.orientation.as_str()),
                class_if(self.label.is_some(), "has-label"),
                self.extra_class.as_deref().unwrap_or(""),
            ]))
            .attr("role", "separator")
            .attr("aria-orientation", self.orientation.as_str());
        match &self.label {
            Some(label) => spec.child(
                ElementSpec::new("span")
                    .class("divider-label")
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
