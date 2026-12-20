//! Respecting `prefers-reduced-motion`.
//!
//! The core cannot query the OS/browser preference itself (that needs
//! `matchMedia`, and Rediv does not re-export web-sys), so callers pass
//! the preference in: on wasm32 read it however your app already talks
//! to the browser, or ship the [`reduced_motion_css`] block and let CSS
//! enforce it. [`Tween::respecting`](crate::Tween::respecting) and
//! [`collapse_duration`] apply a known preference to Rust-driven
//! animation.

/// Whether the user wants full animation or reduced motion.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MotionPreference {
    #[default]
    Full,
    Reduced,
}

impl MotionPreference {
    pub fn from_reduced_flag(reduced: bool) -> Self {
        if reduced {
            MotionPreference::Reduced
        } else {
            MotionPreference::Full
        }
    }

    pub fn is_reduced(self) -> bool {
        self == MotionPreference::Reduced
    }
}

/// Duration to actually use for `duration_ms` under `preference`:
/// unchanged for full motion, `0` (jump straight to the end state)
/// for reduced motion.
pub fn collapse_duration(duration_ms: f64, preference: MotionPreference) -> f64 {
    match preference {
        MotionPreference::Full => duration_ms.max(0.0),
        MotionPreference::Reduced => 0.0,
    }
}

/// The media query that matches users asking for reduced motion.
pub const REDUCED_MOTION_MEDIA_QUERY: &str = "@media (prefers-reduced-motion: reduce)";

/// A CSS block that effectively disables animations and transitions
/// under `selector` for reduced-motion users (the widely used
/// `0.01ms` + one-iteration pattern, which keeps `animationend` /
/// `transitionend` events firing, unlike `animation: none`).
///
/// `selector` is inserted verbatim, e.g. `"*"` or `".animated"`.
pub fn reduced_motion_css(selector: &str) -> String {
    format!(
        "{REDUCED_MOTION_MEDIA_QUERY} {{\n  {selector} {{\n    animation-duration: 0.01ms !important;\n    animation-iteration-count: 1 !important;\n    transition-duration: 0.01ms !important;\n    scroll-behavior: auto !important;\n  }}\n}}"
    )
}
