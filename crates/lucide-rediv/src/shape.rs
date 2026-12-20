//! The primitive SVG shapes an icon is drawn from.
//!
//! Lucide icons live on a 24x24 grid and are stroked, never filled. Every
//! icon in this crate is a static list of these shapes, so rendering an icon
//! is just writing the shapes out with the shared stroke attributes.

use std::fmt::Write as _;

/// One stroked SVG primitive on the 24x24 Lucide grid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// An SVG `<path>` `d` attribute.
    Path(&'static str),
    /// An SVG `<circle>`.
    Circle {
        /// Centre x coordinate.
        cx: f32,
        /// Centre y coordinate.
        cy: f32,
        /// Radius.
        r: f32,
    },
    /// An SVG `<line>`.
    Line {
        /// Start x coordinate.
        x1: f32,
        /// Start y coordinate.
        y1: f32,
        /// End x coordinate.
        x2: f32,
        /// End y coordinate.
        y2: f32,
    },
    /// An SVG `<polyline>` `points` attribute.
    Polyline(&'static str),
    /// An SVG `<polygon>` `points` attribute.
    Polygon(&'static str),
    /// An SVG `<rect>` with a uniform corner radius.
    Rect {
        /// Left edge.
        x: f32,
        /// Top edge.
        y: f32,
        /// Width.
        width: f32,
        /// Height.
        height: f32,
        /// Corner radius.
        rx: f32,
    },
}

impl Shape {
    /// A `<path>` shape; short enough to keep icon tables readable.
    pub const fn path(d: &'static str) -> Self {
        Self::Path(d)
    }

    /// A `<circle>` shape.
    pub const fn circle(cx: f32, cy: f32, r: f32) -> Self {
        Self::Circle { cx, cy, r }
    }

    /// A `<line>` shape.
    pub const fn line(x1: f32, y1: f32, x2: f32, y2: f32) -> Self {
        Self::Line { x1, y1, x2, y2 }
    }

    /// A `<polyline>` shape.
    pub const fn polyline(points: &'static str) -> Self {
        Self::Polyline(points)
    }

    /// A `<polygon>` shape.
    pub const fn polygon(points: &'static str) -> Self {
        Self::Polygon(points)
    }

    /// A `<rect>` shape.
    pub const fn rect(x: f32, y: f32, width: f32, height: f32, rx: f32) -> Self {
        Self::Rect {
            x,
            y,
            width,
            height,
            rx,
        }
    }

    /// Append this shape as SVG markup to `out`.
    pub fn write_svg(&self, out: &mut String) {
        match *self {
            Self::Path(d) => {
                let _ = write!(out, "<path d=\"{d}\"/>");
            }
            Self::Circle { cx, cy, r } => {
                let _ = write!(
                    out,
                    "<circle cx=\"{}\" cy=\"{}\" r=\"{}\"/>",
                    num(cx),
                    num(cy),
                    num(r)
                );
            }
            Self::Line { x1, y1, x2, y2 } => {
                let _ = write!(
                    out,
                    "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"/>",
                    num(x1),
                    num(y1),
                    num(x2),
                    num(y2)
                );
            }
            Self::Polyline(points) => {
                let _ = write!(out, "<polyline points=\"{points}\"/>");
            }
            Self::Polygon(points) => {
                let _ = write!(out, "<polygon points=\"{points}\"/>");
            }
            Self::Rect {
                x,
                y,
                width,
                height,
                rx,
            } => {
                let _ = write!(
                    out,
                    "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\"/>",
                    num(x),
                    num(y),
                    num(width),
                    num(height),
                    num(rx)
                );
            }
        }
    }
}

/// Format a coordinate without a trailing `.0`, the way Lucide writes them.
pub(crate) fn num(value: f32) -> String {
    if value.fract() == 0.0 {
        format!("{}", value as i64)
    } else {
        let mut text = format!("{value:.3}");
        while text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.pop();
        }
        text
    }
}
