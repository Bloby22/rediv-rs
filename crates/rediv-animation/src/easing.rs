//! Easing (timing) functions: map linear progress `t` in `0.0..=1.0`
//! to eased progress.
//!
//! The named curves follow the classic Robert Penner / easings.net
//! definitions. Most stay inside `0.0..=1.0`; `back` and `elastic`
//! deliberately overshoot, exactly like their CSS/JS counterparts.
//! Inputs outside `0.0..=1.0` are clamped before easing.

use std::f64::consts::PI;

/// A CSS `cubic-bezier(x1, y1, x2, y2)` timing curve.
///
/// `x1`/`x2` are clamped to `0.0..=1.0` (as CSS requires, so the curve
/// is a function of x); `y1`/`y2` may overshoot for bounce-like feels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CubicBezier {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
}

impl CubicBezier {
    pub const fn new(x1: f64, y1: f64, x2: f64, y2: f64) -> Self {
        Self {
            x1: clamp01_const(x1),
            y1,
            x2: clamp01_const(x2),
            y2,
        }
    }

    /// CSS `ease`.
    pub const EASE: Self = Self::new(0.25, 0.1, 0.25, 1.0);
    /// CSS `ease-in`.
    pub const EASE_IN: Self = Self::new(0.42, 0.0, 1.0, 1.0);
    /// CSS `ease-out`.
    pub const EASE_OUT: Self = Self::new(0.0, 0.0, 0.58, 1.0);
    /// CSS `ease-in-out`.
    pub const EASE_IN_OUT: Self = Self::new(0.42, 0.0, 0.58, 1.0);

    fn sample_x(&self, t: f64) -> f64 {
        cubic(self.x1, self.x2, t)
    }

    fn sample_y(&self, t: f64) -> f64 {
        cubic(self.y1, self.y2, t)
    }

    fn sample_dx(&self, t: f64) -> f64 {
        // Derivative of the cubic Bezier x component.
        let u = 1.0 - t;
        3.0 * u * u * self.x1 + 6.0 * u * t * (self.x2 - self.x1) + 3.0 * t * t * (1.0 - self.x2)
    }

    /// Evaluate the curve: given progress `x`, return eased `y`.
    ///
    /// Solves `x(t) = x` for the curve parameter with Newton-Raphson,
    /// falling back to bisection when the derivative is too flat
    /// (the same approach browsers use).
    pub fn solve(&self, x: f64) -> f64 {
        let x = x.clamp(0.0, 1.0);
        if x == 0.0 || x == 1.0 {
            return x;
        }
        // Newton-Raphson first: fast for well-behaved curves.
        let mut t = x;
        for _ in 0..8 {
            let error = self.sample_x(t) - x;
            if error.abs() < 1e-6 {
                return self.sample_y(t);
            }
            let slope = self.sample_dx(t);
            if slope.abs() < 1e-6 {
                break;
            }
            t -= error / slope;
            if !(0.0..=1.0).contains(&t) {
                break;
            }
        }
        // Bisection fallback: x(t) is monotonic because x1, x2 in [0, 1].
        let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
        t = x;
        for _ in 0..32 {
            let value = self.sample_x(t);
            if (value - x).abs() < 1e-6 {
                break;
            }
            if value < x {
                lo = t;
            } else {
                hi = t;
            }
            t = (lo + hi) / 2.0;
        }
        self.sample_y(t)
    }

    /// `cubic-bezier(x1, y1, x2, y2)` CSS text.
    pub fn to_css(self) -> String {
        format!(
            "cubic-bezier({}, {}, {}, {})",
            crate::format::num(self.x1),
            crate::format::num(self.y1),
            crate::format::num(self.x2),
            crate::format::num(self.y2)
        )
    }
}

const fn clamp01_const(value: f64) -> f64 {
    if value < 0.0 {
        0.0
    } else if value > 1.0 {
        1.0
    } else {
        value
    }
}

fn cubic(a: f64, b: f64, t: f64) -> f64 {
    let u = 1.0 - t;
    3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t
}

/// Where the jumps happen in a `steps()` easing (CSS `jump-*` terms).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum JumpTerm {
    /// Jump at the start of each interval (`jump-start`, `step-start`
    /// for one step). The end value is reached early.
    Start,
    /// Jump at the end of each interval (`jump-end`, the CSS default).
    #[default]
    End,
    /// No jump at either end; needs at least 2 steps.
    None,
    /// Jump at both ends; neither endpoint value is held.
    Both,
}

impl JumpTerm {
    pub fn to_css(self) -> &'static str {
        match self {
            JumpTerm::Start => "jump-start",
            JumpTerm::End => "jump-end",
            JumpTerm::None => "jump-none",
            JumpTerm::Both => "jump-both",
        }
    }
}

/// An easing function. Cheap to copy; pass it to tweens, keyframes and
/// CSS builders.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Easing {
    Linear,
    QuadIn,
    QuadOut,
    QuadInOut,
    CubicIn,
    CubicOut,
    CubicInOut,
    QuartIn,
    QuartOut,
    QuartInOut,
    SineIn,
    SineOut,
    SineInOut,
    ExpoIn,
    ExpoOut,
    ExpoInOut,
    CircIn,
    CircOut,
    CircInOut,
    /// Overshoots past the target, then settles back.
    BackIn,
    BackOut,
    BackInOut,
    /// Spring-like oscillation around the target.
    ElasticIn,
    ElasticOut,
    ElasticInOut,
    /// Falls and bounces, like a dropped ball.
    BounceIn,
    BounceOut,
    BounceInOut,
    CubicBezier(CubicBezier),
    /// Discrete steps, e.g. sprite-sheet / typewriter effects.
    Steps {
        count: u32,
        jump: JumpTerm,
    },
}

impl Default for Easing {
    /// CSS default timing function, `ease`.
    fn default() -> Self {
        Easing::CubicBezier(CubicBezier::EASE)
    }
}

impl Easing {
    /// CSS `ease`.
    pub const EASE: Self = Easing::CubicBezier(CubicBezier::EASE);
    /// CSS `ease-in`.
    pub const EASE_IN: Self = Easing::CubicBezier(CubicBezier::EASE_IN);
    /// CSS `ease-out`.
    pub const EASE_OUT: Self = Easing::CubicBezier(CubicBezier::EASE_OUT);
    /// CSS `ease-in-out`.
    pub const EASE_IN_OUT: Self = Easing::CubicBezier(CubicBezier::EASE_IN_OUT);

    pub const fn cubic_bezier(x1: f64, y1: f64, x2: f64, y2: f64) -> Self {
        Easing::CubicBezier(CubicBezier::new(x1, y1, x2, y2))
    }

    pub const fn steps(count: u32) -> Self {
        Easing::Steps {
            count,
            jump: JumpTerm::End,
        }
    }

    pub const fn steps_with(count: u32, jump: JumpTerm) -> Self {
        Easing::Steps { count, jump }
    }

    /// Parse a CSS timing-function name (`linear`, `ease`, `ease-in`,
    /// `ease-out`, `ease-in-out`, `step-start`, `step-end`) or one of
    /// this crate's curve names (`ease-out-cubic`, `bounce-out`, ...).
    /// `cubic-bezier(...)` / `steps(...)` text is not parsed.
    pub fn named(name: &str) -> Option<Self> {
        Some(match name.trim().to_ascii_lowercase().as_str() {
            "linear" => Easing::Linear,
            "ease" => Easing::EASE,
            "ease-in" => Easing::EASE_IN,
            "ease-out" => Easing::EASE_OUT,
            "ease-in-out" => Easing::EASE_IN_OUT,
            "step-start" => Easing::steps_with(1, JumpTerm::Start),
            "step-end" => Easing::steps_with(1, JumpTerm::End),
            "quad-in" | "ease-in-quad" => Easing::QuadIn,
            "quad-out" | "ease-out-quad" => Easing::QuadOut,
            "quad-in-out" | "ease-in-out-quad" => Easing::QuadInOut,
            "cubic-in" | "ease-in-cubic" => Easing::CubicIn,
            "cubic-out" | "ease-out-cubic" => Easing::CubicOut,
            "cubic-in-out" | "ease-in-out-cubic" => Easing::CubicInOut,
            "quart-in" | "ease-in-quart" => Easing::QuartIn,
            "quart-out" | "ease-out-quart" => Easing::QuartOut,
            "quart-in-out" | "ease-in-out-quart" => Easing::QuartInOut,
            "sine-in" | "ease-in-sine" => Easing::SineIn,
            "sine-out" | "ease-out-sine" => Easing::SineOut,
            "sine-in-out" | "ease-in-out-sine" => Easing::SineInOut,
            "expo-in" | "ease-in-expo" => Easing::ExpoIn,
            "expo-out" | "ease-out-expo" => Easing::ExpoOut,
            "expo-in-out" | "ease-in-out-expo" => Easing::ExpoInOut,
            "circ-in" | "ease-in-circ" => Easing::CircIn,
            "circ-out" | "ease-out-circ" => Easing::CircOut,
            "circ-in-out" | "ease-in-out-circ" => Easing::CircInOut,
            "back-in" | "ease-in-back" => Easing::BackIn,
            "back-out" | "ease-out-back" => Easing::BackOut,
            "back-in-out" | "ease-in-out-back" => Easing::BackInOut,
            "elastic-in" | "ease-in-elastic" => Easing::ElasticIn,
            "elastic-out" | "ease-out-elastic" => Easing::ElasticOut,
            "elastic-in-out" | "ease-in-out-elastic" => Easing::ElasticInOut,
            "bounce-in" | "ease-in-bounce" => Easing::BounceIn,
            "bounce-out" | "ease-out-bounce" => Easing::BounceOut,
            "bounce-in-out" | "ease-in-out-bounce" => Easing::BounceInOut,
            _ => return None,
        })
    }

    /// Apply the easing to progress `t` (clamped to `0.0..=1.0` first).
    pub fn apply(&self, t: f64) -> f64 {
        let t = t.clamp(0.0, 1.0);
        match *self {
            Easing::Linear => t,
            Easing::QuadIn => t * t,
            Easing::QuadOut => 1.0 - (1.0 - t) * (1.0 - t),
            Easing::QuadInOut => in_out(t, |x| x * x),
            Easing::CubicIn => t * t * t,
            Easing::CubicOut => 1.0 - (1.0 - t).powi(3),
            Easing::CubicInOut => in_out(t, |x| x * x * x),
            Easing::QuartIn => t.powi(4),
            Easing::QuartOut => 1.0 - (1.0 - t).powi(4),
            Easing::QuartInOut => in_out(t, |x| x.powi(4)),
            Easing::SineIn => 1.0 - (t * PI / 2.0).cos(),
            Easing::SineOut => (t * PI / 2.0).sin(),
            Easing::SineInOut => -(PI * t).cos() / 2.0 + 0.5,
            Easing::ExpoIn => {
                if t == 0.0 {
                    0.0
                } else {
                    2f64.powf(10.0 * t - 10.0)
                }
            }
            Easing::ExpoOut => {
                if t == 1.0 {
                    1.0
                } else {
                    1.0 - 2f64.powf(-10.0 * t)
                }
            }
            Easing::ExpoInOut => {
                if t == 0.0 || t == 1.0 {
                    t
                } else if t < 0.5 {
                    2f64.powf(20.0 * t - 10.0) / 2.0
                } else {
                    (2.0 - 2f64.powf(-20.0 * t + 10.0)) / 2.0
                }
            }
            Easing::CircIn => 1.0 - (1.0 - t * t).sqrt(),
            Easing::CircOut => (1.0 - (t - 1.0) * (t - 1.0)).sqrt(),
            Easing::CircInOut => {
                if t < 0.5 {
                    (1.0 - (1.0 - (2.0 * t).powi(2)).sqrt()) / 2.0
                } else {
                    ((1.0 - (-2.0 * t + 2.0).powi(2)).sqrt() + 1.0) / 2.0
                }
            }
            Easing::BackIn => back_in(t, BACK_OVERSHOOT),
            Easing::BackOut => {
                1.0 + (BACK_OVERSHOOT + 1.0) * (t - 1.0).powi(3)
                    + BACK_OVERSHOOT * (t - 1.0).powi(2)
            }
            Easing::BackInOut => {
                let s = BACK_OVERSHOOT * 1.525;
                if t < 0.5 {
                    ((2.0 * t).powi(2) * ((s + 1.0) * 2.0 * t - s)) / 2.0
                } else {
                    ((2.0 * t - 2.0).powi(2) * ((s + 1.0) * (t * 2.0 - 2.0) + s) + 2.0) / 2.0
                }
            }
            Easing::ElasticIn => {
                if t == 0.0 || t == 1.0 {
                    t
                } else {
                    -2f64.powf(10.0 * t - 10.0) * ((t * 10.0 - 10.75) * ELASTIC_PERIOD).sin()
                }
            }
            Easing::ElasticOut => {
                if t == 0.0 || t == 1.0 {
                    t
                } else {
                    2f64.powf(-10.0 * t) * ((t * 10.0 - 0.75) * ELASTIC_PERIOD).sin() + 1.0
                }
            }
            Easing::ElasticInOut => {
                if t == 0.0 || t == 1.0 {
                    t
                } else if t < 0.5 {
                    -(2f64.powf(20.0 * t - 10.0)
                        * ((20.0 * t - 11.125) * ELASTIC_PERIOD_IN_OUT).sin())
                        / 2.0
                } else {
                    (2f64.powf(-20.0 * t + 10.0)
                        * ((20.0 * t - 11.125) * ELASTIC_PERIOD_IN_OUT).sin())
                        / 2.0
                        + 1.0
                }
            }
            Easing::BounceOut => bounce_out(t),
            Easing::BounceIn => 1.0 - bounce_out(1.0 - t),
            Easing::BounceInOut => {
                if t < 0.5 {
                    (1.0 - bounce_out(1.0 - 2.0 * t)) / 2.0
                } else {
                    (1.0 + bounce_out(2.0 * t - 1.0)) / 2.0
                }
            }
            Easing::CubicBezier(bezier) => bezier.solve(t),
            Easing::Steps { count, jump } => steps_apply(count, jump, t),
        }
    }

    /// CSS `animation-timing-function` / `transition-timing-function`
    /// text, or `None` when CSS has no equivalent (elastic and bounce
    /// cannot be expressed as one `cubic-bezier()`; drive those from
    /// Rust sampling or bake them into `@keyframes` stops).
    ///
    /// Polynomial/sine/expo/circ/back curves use the standard
    /// cubic-bezier approximations published by easings.net, so the
    /// browser curve is close to, not bit-identical with, [`apply`].
    ///
    /// [`apply`]: Easing::apply
    pub fn to_css(self) -> Option<String> {
        let bezier = |x1, y1, x2, y2| Some(CubicBezier::new(x1, y1, x2, y2).to_css());
        match self {
            Easing::Linear => Some("linear".to_string()),
            Easing::QuadIn => bezier(0.11, 0.0, 0.5, 0.0),
            Easing::QuadOut => bezier(0.5, 1.0, 0.89, 1.0),
            Easing::QuadInOut => bezier(0.45, 0.0, 0.55, 1.0),
            Easing::CubicIn => bezier(0.32, 0.0, 0.67, 0.0),
            Easing::CubicOut => bezier(0.33, 1.0, 0.68, 1.0),
            Easing::CubicInOut => bezier(0.65, 0.0, 0.35, 1.0),
            Easing::QuartIn => bezier(0.5, 0.0, 0.75, 0.0),
            Easing::QuartOut => bezier(0.25, 1.0, 0.5, 1.0),
            Easing::QuartInOut => bezier(0.76, 0.0, 0.24, 1.0),
            Easing::SineIn => bezier(0.12, 0.0, 0.39, 0.0),
            Easing::SineOut => bezier(0.61, 1.0, 0.88, 1.0),
            Easing::SineInOut => bezier(0.37, 0.0, 0.63, 1.0),
            Easing::ExpoIn => bezier(0.7, 0.0, 0.84, 0.0),
            Easing::ExpoOut => bezier(0.16, 1.0, 0.3, 1.0),
            Easing::ExpoInOut => bezier(0.87, 0.0, 0.13, 1.0),
            Easing::CircIn => bezier(0.55, 0.0, 1.0, 0.45),
            Easing::CircOut => bezier(0.0, 0.55, 0.45, 1.0),
            Easing::CircInOut => bezier(0.85, 0.0, 0.15, 1.0),
            Easing::BackIn => bezier(0.36, 0.0, 0.66, -0.56),
            Easing::BackOut => bezier(0.34, 1.56, 0.64, 1.0),
            Easing::BackInOut => bezier(0.68, -0.6, 0.32, 1.6),
            Easing::ElasticIn
            | Easing::ElasticOut
            | Easing::ElasticInOut
            | Easing::BounceIn
            | Easing::BounceOut
            | Easing::BounceInOut => None,
            Easing::CubicBezier(bezier_curve) => {
                // Emit the CSS keyword when it matches exactly.
                match bezier_curve {
                    CubicBezier::EASE => Some("ease".to_string()),
                    CubicBezier::EASE_IN => Some("ease-in".to_string()),
                    CubicBezier::EASE_OUT => Some("ease-out".to_string()),
                    CubicBezier::EASE_IN_OUT => Some("ease-in-out".to_string()),
                    other => Some(other.to_css()),
                }
            }
            Easing::Steps { count, jump } => {
                let count = count.max(1);
                Some(match (count, jump) {
                    (1, JumpTerm::Start) => "step-start".to_string(),
                    (1, JumpTerm::End) => "step-end".to_string(),
                    _ => format!("steps({count}, {})", jump.to_css()),
                })
            }
        }
    }

    /// [`to_css`](Easing::to_css), degrading elastic/bounce to `linear`.
    /// Used by the CSS shorthand builders, which must emit something;
    /// check `to_css()` yourself if that degradation matters.
    pub fn css_or_linear(&self) -> String {
        self.to_css().unwrap_or_else(|| "linear".to_string())
    }
}

const BACK_OVERSHOOT: f64 = 1.70158;
const ELASTIC_PERIOD: f64 = 2.0 * PI / 3.0;
const ELASTIC_PERIOD_IN_OUT: f64 = 2.0 * PI / 4.5;

fn in_out(t: f64, ease_in: impl Fn(f64) -> f64) -> f64 {
    if t < 0.5 {
        ease_in(2.0 * t) / 2.0
    } else {
        1.0 - ease_in(2.0 - 2.0 * t) / 2.0
    }
}

fn back_in(t: f64, overshoot: f64) -> f64 {
    (overshoot + 1.0) * t * t * t - overshoot * t * t
}

fn bounce_out(t: f64) -> f64 {
    const N1: f64 = 7.5625;
    const D1: f64 = 2.75;
    if t < 1.0 / D1 {
        N1 * t * t
    } else if t < 2.0 / D1 {
        let t = t - 1.5 / D1;
        N1 * t * t + 0.75
    } else if t < 2.5 / D1 {
        let t = t - 2.25 / D1;
        N1 * t * t + 0.9375
    } else {
        let t = t - 2.625 / D1;
        N1 * t * t + 0.984375
    }
}

fn steps_apply(count: u32, jump: JumpTerm, t: f64) -> f64 {
    if t >= 1.0 {
        return 1.0;
    }
    match jump {
        JumpTerm::End => {
            let n = count.max(1) as f64;
            (t * n).floor() / n
        }
        JumpTerm::Start => {
            let n = count.max(1) as f64;
            ((t * n).floor() + 1.0).min(n) / n
        }
        JumpTerm::None => {
            // CSS requires at least 2 steps here.
            let n = count.max(2) as f64;
            ((t * n).floor() / (n - 1.0)).min(1.0)
        }
        JumpTerm::Both => {
            let n = count.max(1) as f64;
            ((t * n).floor() + 1.0) / (n + 1.0)
        }
    }
}
