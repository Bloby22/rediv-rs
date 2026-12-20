//! Shared vocabulary: semantic [`Variant`]s, [`Size`]s and class joining.

/// A semantic color variant, shared by buttons, badges, progress bars
/// and friends. The suffix is the part after the component prefix in the
/// generated class name: `Variant::Danger` on a button is `btn-danger`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Variant {
    /// The main call to action.
    #[default]
    Primary,
    /// A supporting action.
    Secondary,
    /// Destructive actions and errors.
    Danger,
    /// Confirmation and positive state.
    Success,
    /// Caution.
    Warning,
    /// Plain gray, no semantic color.
    Neutral,
    /// No background until hovered.
    Ghost,
    /// Transparent with a visible border.
    Outline,
}

impl Variant {
    /// The class-name suffix, e.g. `"danger"` for `btn-danger`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Variant::Primary => "primary",
            Variant::Secondary => "secondary",
            Variant::Danger => "danger",
            Variant::Success => "success",
            Variant::Warning => "warning",
            Variant::Neutral => "neutral",
            Variant::Ghost => "ghost",
            Variant::Outline => "outline",
        }
    }

    /// Whether this variant is a filled semantic color (as opposed to
    /// the transparent `Ghost`/`Outline` treatments).
    pub fn is_filled(&self) -> bool {
        !matches!(self, Variant::Ghost | Variant::Outline)
    }
}

/// A component size. The suffix goes after the component prefix:
/// `Size::Lg` on a button is `btn-lg`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Size {
    /// Extra small.
    Xs,
    /// Small.
    Sm,
    /// Medium, the default.
    #[default]
    Md,
    /// Large.
    Lg,
    /// Extra large.
    Xl,
}

impl Size {
    /// The class-name suffix, e.g. `"lg"` for `btn-lg`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Size::Xs => "xs",
            Size::Sm => "sm",
            Size::Md => "md",
            Size::Lg => "lg",
            Size::Xl => "xl",
        }
    }
}

/// Join class fragments into one `class` attribute value, dropping
/// empty fragments and collapsing the whitespace inside each fragment.
///
/// ```
/// use rediv_ui::{class_if, classes};
///
/// let active = true;
/// assert_eq!(
///     classes(&["btn", "btn-primary", class_if(active, "is-active"), ""]),
///     "btn btn-primary is-active"
/// );
/// ```
pub fn classes(parts: &[&str]) -> String {
    let mut out = String::new();
    for part in parts {
        for class in part.split_whitespace() {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(class);
        }
    }
    out
}

/// `class` when `enabled`, otherwise an empty fragment for [`classes`].
pub fn class_if(enabled: bool, class: &str) -> &str {
    if enabled { class } else { "" }
}
