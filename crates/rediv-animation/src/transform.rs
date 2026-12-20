//! 2D geometry, CSS transforms and FLIP animation math.
//!
//! FLIP (First, Last, Invert, Play): record an element's rect before a
//! layout change (**First**), let layout change and record the new rect
//! (**Last**), apply the inverse transform so it *looks* unmoved
//! (**Invert**), then animate that transform to identity (**Play**).
//! [`flip_invert`] computes the Invert step; animating to
//! [`Transform::identity`] is a plain [`Tween`](crate::Tween).

use crate::lerp::Lerp;

/// A 2D point in CSS pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

impl Lerp for Point {
    fn lerp(&self, other: &Self, t: f64) -> Self {
        Self {
            x: self.x.lerp(&other.x, t),
            y: self.y.lerp(&other.y, t),
        }
    }
}

/// An axis-aligned rectangle in CSS pixels, like `getBoundingClientRect`
/// (position plus size; `x`/`y` is the top-left corner).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn left(&self) -> f64 {
        self.x
    }

    pub fn top(&self) -> f64 {
        self.y
    }

    pub fn right(&self) -> f64 {
        self.x + self.width
    }

    pub fn bottom(&self) -> f64 {
        self.y + self.height
    }

    pub fn center(&self) -> Point {
        Point::new(self.x + self.width / 2.0, self.y + self.height / 2.0)
    }
}

impl Lerp for Rect {
    fn lerp(&self, other: &Self, t: f64) -> Self {
        Self {
            x: self.x.lerp(&other.x, t),
            y: self.y.lerp(&other.y, t),
            width: self.width.lerp(&other.width, t),
            height: self.height.lerp(&other.height, t),
        }
    }
}

/// A 2D CSS transform: translate (px), scale, rotate and skew (deg).
///
/// Component order in [`to_css`](Transform::to_css) is translate, then
/// rotate, then scale, then skew — matching how the FLIP invert and
/// typical UI motion compose. This is not a general matrix type: no
/// `matrix()`, no 3D, no transform-origin handling (CSS default origin
/// is the element center; FLIP scale math here assumes top-left
/// origin, so set `transform-origin: top left` on FLIP-animated
/// elements, as most FLIP implementations do).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    pub translate_x: f64,
    pub translate_y: f64,
    pub scale_x: f64,
    pub scale_y: f64,
    pub rotate_deg: f64,
    pub skew_x_deg: f64,
    pub skew_y_deg: f64,
}

impl Default for Transform {
    fn default() -> Self {
        Self::identity()
    }
}

impl Transform {
    pub const fn identity() -> Self {
        Self {
            translate_x: 0.0,
            translate_y: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            rotate_deg: 0.0,
            skew_x_deg: 0.0,
            skew_y_deg: 0.0,
        }
    }

    pub fn translate(x: f64, y: f64) -> Self {
        Self {
            translate_x: x,
            translate_y: y,
            ..Self::identity()
        }
    }

    pub fn scale(x: f64, y: f64) -> Self {
        Self {
            scale_x: x,
            scale_y: y,
            ..Self::identity()
        }
    }

    pub fn rotate(deg: f64) -> Self {
        Self {
            rotate_deg: deg,
            ..Self::identity()
        }
    }

    pub fn with_translate(mut self, x: f64, y: f64) -> Self {
        self.translate_x = x;
        self.translate_y = y;
        self
    }

    pub fn with_scale(mut self, x: f64, y: f64) -> Self {
        self.scale_x = x;
        self.scale_y = y;
        self
    }

    pub fn with_rotate(mut self, deg: f64) -> Self {
        self.rotate_deg = deg;
        self
    }

    pub fn with_skew(mut self, x_deg: f64, y_deg: f64) -> Self {
        self.skew_x_deg = x_deg;
        self.skew_y_deg = y_deg;
        self
    }

    pub fn is_identity(&self) -> bool {
        *self == Self::identity()
    }

    /// CSS `transform` value; identity parts are omitted and a fully
    /// identity transform is `"none"`.
    pub fn to_css(self) -> String {
        use crate::format::num;
        let mut parts: Vec<String> = Vec::new();
        if self.translate_x != 0.0 || self.translate_y != 0.0 {
            parts.push(format!(
                "translate({}px, {}px)",
                num(self.translate_x),
                num(self.translate_y)
            ));
        }
        if self.rotate_deg != 0.0 {
            parts.push(format!("rotate({}deg)", num(self.rotate_deg)));
        }
        if self.scale_x != 1.0 || self.scale_y != 1.0 {
            if self.scale_x == self.scale_y {
                parts.push(format!("scale({})", num(self.scale_x)));
            } else {
                parts.push(format!(
                    "scale({}, {})",
                    num(self.scale_x),
                    num(self.scale_y)
                ));
            }
        }
        if self.skew_x_deg != 0.0 {
            parts.push(format!("skewX({}deg)", num(self.skew_x_deg)));
        }
        if self.skew_y_deg != 0.0 {
            parts.push(format!("skewY({}deg)", num(self.skew_y_deg)));
        }
        if parts.is_empty() {
            "none".to_string()
        } else {
            parts.join(" ")
        }
    }
}

impl Lerp for Transform {
    fn lerp(&self, other: &Self, t: f64) -> Self {
        Self {
            translate_x: self.translate_x.lerp(&other.translate_x, t),
            translate_y: self.translate_y.lerp(&other.translate_y, t),
            scale_x: self.scale_x.lerp(&other.scale_x, t),
            scale_y: self.scale_y.lerp(&other.scale_y, t),
            rotate_deg: self.rotate_deg.lerp(&other.rotate_deg, t),
            skew_x_deg: self.skew_x_deg.lerp(&other.skew_x_deg, t),
            skew_y_deg: self.skew_y_deg.lerp(&other.skew_y_deg, t),
        }
    }
}

/// The FLIP **Invert** step: the transform that makes an element laid
/// out at `last` appear at `first`. Animate from this to
/// [`Transform::identity`] to play the FLIP.
///
/// Assumes `transform-origin: top left`. A zero-size `last` rect (e.g.
/// `display: none`) yields scale `1` on that axis instead of dividing
/// by zero.
pub fn flip_invert(first: Rect, last: Rect) -> Transform {
    let scale_x = if last.width == 0.0 {
        1.0
    } else {
        first.width / last.width
    };
    let scale_y = if last.height == 0.0 {
        1.0
    } else {
        first.height / last.height
    };
    Transform {
        translate_x: first.x - last.x,
        translate_y: first.y - last.y,
        scale_x,
        scale_y,
        ..Transform::identity()
    }
}
