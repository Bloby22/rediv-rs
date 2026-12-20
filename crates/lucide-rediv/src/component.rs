//! The Rediv component form of an icon (wasm32 only).

use rediv::prelude::{Element, el};

use crate::icon::IconData;
use crate::props::IconProps;
use crate::shape::num;

/// Render an icon as a Rediv element, ready to drop into a component.
///
/// ```ignore
/// use lucide_rediv::{icon, icons::CHECK, IconProps};
/// use rediv::prelude::*;
///
/// fn saved_badge() -> Element {
///     el("span")
///         .class("badge")
///         .child(icon(CHECK, IconProps::new().size(16)))
///         .child("Saved")
///         .build()
/// }
/// ```
///
/// The shapes are set as the `<svg>` element's inner HTML, because the
/// runtime creates elements with `document.createElement`, which does not
/// put child `<path>` elements into the SVG namespace.
pub fn icon(data: IconData, props: IconProps) -> Element {
    let mut element = el("svg")
        .attr("xmlns", "http://www.w3.org/2000/svg")
        .attr("width", num(props.size))
        .attr("height", num(props.size))
        .attr("viewBox", "0 0 24 24")
        .attr("fill", "none")
        .attr("stroke", props.color.as_deref().unwrap_or("currentColor"))
        .attr("stroke-width", num(props.stroke_width))
        .attr("stroke-linecap", "round")
        .attr("stroke-linejoin", "round")
        .class(format!("lucide lucide-{}", data.name()));
    if let Some(class) = &props.class {
        element = element.class(class.clone());
    }
    match &props.title {
        Some(title) => {
            element = element
                .attr("role", "img")
                .attr("aria-label", title.clone());
        }
        None => {
            element = element.attr("aria-hidden", "true");
        }
    }
    element.inner_html(data.inner_svg()).build()
}

/// Render an icon looked up by Lucide name, for example `"arrow-right"`.
///
/// Returns `None` for a name this crate does not ship, so dynamic names from
/// configuration or content fail visibly instead of rendering nothing.
pub fn icon_by_name(name: &str, props: IconProps) -> Option<Element> {
    crate::icons::by_name(name).map(|data| icon(data, props))
}
