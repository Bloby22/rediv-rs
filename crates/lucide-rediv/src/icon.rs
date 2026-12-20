//! One icon: a name plus the shapes that draw it.

use std::fmt::Write as _;

use crate::props::IconProps;
use crate::shape::{Shape, num};

/// A single Lucide-style icon: its kebab-case name and static shape data.
///
/// Icons are constants, for example [`crate::icons::CHECK`], so they can be
/// stored, compared and passed around without allocation. Render one with
/// [`IconData::svg`] anywhere, or with `lucide_rediv::icon` inside a Rediv
/// component on wasm32.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconData {
    name: &'static str,
    shapes: &'static [Shape],
}

impl IconData {
    /// Define an icon. The name is the Lucide kebab-case name, for example
    /// `"arrow-right"`.
    pub const fn new(name: &'static str, shapes: &'static [Shape]) -> Self {
        Self { name, shapes }
    }

    /// The Lucide kebab-case name, for example `"arrow-right"`.
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// The shapes that draw this icon on the 24x24 grid.
    pub const fn shapes(&self) -> &'static [Shape] {
        self.shapes
    }

    /// The full `<svg>...</svg>` markup for this icon.
    ///
    /// ```
    /// use lucide_rediv::{icons::ARROW_RIGHT, IconProps};
    ///
    /// let svg = ARROW_RIGHT.svg(IconProps::new().size(20).title("Continue"));
    /// assert!(svg.starts_with("<svg"));
    /// assert!(svg.contains("aria-label=\"Continue\""));
    /// ```
    pub fn svg(&self, props: IconProps) -> String {
        let mut out = String::with_capacity(256 + self.shapes.len() * 48);
        let _ = write!(
            out,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" \
             viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" \
             stroke-linecap=\"round\" stroke-linejoin=\"round\" class=\"lucide lucide-{}{}\"",
            num(props.size),
            num(props.size),
            escape_attr(props.color.as_deref().unwrap_or("currentColor")),
            num(props.stroke_width),
            self.name,
            props
                .class
                .as_deref()
                .map(|class| format!(" {}", escape_attr(class)))
                .unwrap_or_default(),
        );
        match &props.title {
            Some(title) => {
                let _ = write!(
                    out,
                    " role=\"img\" aria-label=\"{}\"><title>{}</title>",
                    escape_attr(title),
                    escape_text(title)
                );
            }
            None => out.push_str(" aria-hidden=\"true\">"),
        }
        out.push_str(&self.inner_svg());
        out.push_str("</svg>");
        out
    }

    /// Only the inner shapes, without the surrounding `<svg>` element.
    ///
    /// The Rediv component uses this as the element's inner HTML; it is also
    /// handy when embedding an icon into markup you build yourself. The
    /// caller is responsible for the stroke attributes on the parent.
    pub fn inner_svg(&self) -> String {
        let mut out = String::with_capacity(self.shapes.len() * 48);
        for shape in self.shapes {
            shape.write_svg(&mut out);
        }
        out
    }
}

impl std::fmt::Display for IconData {
    /// The icon name, for example `arrow-right`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name)
    }
}

/// Escape a value for use inside a double-quoted HTML attribute.
pub(crate) fn escape_attr(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Escape a value for use as HTML text content.
pub(crate) fn escape_text(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
    out
}
