//! Linear interpolation for animatable values.

/// A value that can be interpolated between two endpoints.
///
/// `t` is eased progress; it is normally in `0.0..=1.0` but overshooting
/// easings (back, elastic) pass values outside that range, and
/// implementations should extrapolate rather than clamp — except where
/// the value type itself is bounded, like [`Color`](crate::Color)
/// channels.
pub trait Lerp: Clone {
    fn lerp(&self, other: &Self, t: f64) -> Self;
}

impl Lerp for f64 {
    fn lerp(&self, other: &Self, t: f64) -> Self {
        self + (other - self) * t
    }
}

impl Lerp for f32 {
    fn lerp(&self, other: &Self, t: f64) -> Self {
        (*self as f64).lerp(&(*other as f64), t) as f32
    }
}

/// `(x, y)` pairs, e.g. a 2D position without a named type.
impl Lerp for (f64, f64) {
    fn lerp(&self, other: &Self, t: f64) -> Self {
        (self.0.lerp(&other.0, t), self.1.lerp(&other.1, t))
    }
}

impl Lerp for [f64; 2] {
    fn lerp(&self, other: &Self, t: f64) -> Self {
        [self[0].lerp(&other[0], t), self[1].lerp(&other[1], t)]
    }
}

impl Lerp for [f64; 4] {
    fn lerp(&self, other: &Self, t: f64) -> Self {
        [
            self[0].lerp(&other[0], t),
            self[1].lerp(&other[1], t),
            self[2].lerp(&other[2], t),
            self[3].lerp(&other[3], t),
        ]
    }
}
