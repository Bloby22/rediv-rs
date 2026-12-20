//! Presentation options shared by the SVG string and the Rediv component.

/// A size or stroke width given as an integer or a float.
///
/// Implemented for `u32`, `i32`, `usize`, `f32` and `f64`, so both
/// `.size(16)` and `.size(16.5)` work.
pub trait Dimension {
    /// The value as `f32`.
    fn into_f32(self) -> f32;
}

macro_rules! impl_dimension {
    ($($type:ty),+ $(,)?) => {
        $(
            impl Dimension for $type {
                fn into_f32(self) -> f32 {
                    self as f32
                }
            }
        )+
    };
}

impl_dimension!(u32, i32, usize, f32, f64);

/// How an icon is presented: size, stroke, colour and accessibility.
///
/// The defaults match Lucide: 24x24, a stroke width of 2, `currentColor`,
/// and decorative (`aria-hidden`) unless a title is given.
///
/// ```
/// use lucide_rediv::{icons::CHECK, IconProps};
///
/// let svg = CHECK.svg(IconProps::new().size(16).class("text-green-500"));
/// assert!(svg.contains("width=\"16\""));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct IconProps {
    pub(crate) size: f32,
    pub(crate) stroke_width: f32,
    pub(crate) color: Option<String>,
    pub(crate) class: Option<String>,
    pub(crate) title: Option<String>,
}

impl Default for IconProps {
    fn default() -> Self {
        Self {
            size: 24.0,
            stroke_width: 2.0,
            color: None,
            class: None,
            title: None,
        }
    }
}

impl IconProps {
    /// Default Lucide presentation: 24x24, stroke width 2, `currentColor`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Width and height in pixels. Values below 1 are clamped to 1.
    pub fn size(mut self, size: impl Dimension) -> Self {
        self.size = size.into_f32().max(1.0);
        self
    }

    /// Stroke width on the 24x24 grid. Lucide's default is 2; values below
    /// 0.1 are clamped so the icon never disappears entirely.
    pub fn stroke_width(mut self, stroke_width: impl Dimension) -> Self {
        self.stroke_width = stroke_width.into_f32().max(0.1);
        self
    }

    /// Stroke colour. Without this the icon inherits `currentColor`, so it
    /// follows the surrounding text colour.
    pub fn color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// CSS class added to the `<svg>` element, after the generated
    /// `lucide lucide-<name>` classes.
    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.class = Some(class.into());
        self
    }

    /// Accessible name. With a title the icon gets `role="img"` and an
    /// `aria-label` (plus an SVG `<title>` in the string form); without one
    /// it is decorative and hidden from assistive technology. Give a title
    /// when the icon is the only label of a control, and leave it off when
    /// visible text already says the same thing.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }
}
