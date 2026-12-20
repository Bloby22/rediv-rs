//! Animation for Rediv, in pure Rust with no dependencies.
//!
//! Everything in the core is a pure function of injected time
//! (milliseconds supplied by the caller), so it works and tests on
//! native targets and in the browser alike:
//!
//! - [`Easing`] — linear, quad/cubic/quart, sine, expo, circ, back,
//!   elastic and bounce curves (in/out/in-out), a CSS
//!   [`CubicBezier`] solver, and `steps()` with CSS jump terms.
//! - [`Tween`] — interpolate any [`Lerp`] value (`f64`, `f32`, points,
//!   [`Color`], [`Transform`], [`Rect`]) with delay, easing, repeats
//!   (count or infinite), direction/yoyo and fill mode.
//! - [`Keyframes`] / [`CssKeyframes`] — offset stops with per-segment
//!   easing, sampled in Rust or emitted as CSS `@keyframes`, plus
//!   [`AnimationCss`] and [`Transition`] shorthand builders.
//! - [`Spring`] / [`SpringValue`] — damped-oscillator physics with
//!   react-spring-style presets, velocity-preserving retargeting and
//!   settle detection.
//! - [`Timeline`] — parallel tracks, sequential chaining and stagger
//!   waves, sampled together; [`Player`] — play/pause/seek/rate/loop
//!   state machine over injected timestamps.
//! - [`flip_invert`] — FLIP animation math (first/last rect → invert
//!   transform), [`Transform::to_css`], [`Color`] parsing/interpolation.
//! - Reduced motion: [`MotionPreference`], [`Tween::respecting`],
//!   [`collapse_duration`] and a ready-made [`reduced_motion_css`]
//!   block. The preference itself is passed in — the core cannot query
//!   `prefers-reduced-motion`.
//!
//! On wasm32 with the default `rediv` feature, the bridge injects
//! generated CSS through the runtime's `inject_style` and drives frame
//! loops through its `requestAnimationFrame`-backed scheduler
//! (`inject_css`, `inject_keyframes`, `inject_animation`, `drive`,
//! `drive_estimated`, `bind_tween_to_state`, `use_tween`). Rediv does
//! not re-export web-sys or a clock, so `drive` takes a caller-supplied
//! millisecond clock and `drive_estimated` approximates 60fps frame
//! counts (documented drift on 120Hz displays). Disable default
//! features for the pure core on any target.
//!
//! ```rust
//! use rediv_animation::{Easing, Keyframes, Phase, Tween};
//!
//! // A fading, rising card: sample the tween at injected times.
//! let fade = Tween::new(0.0, 1.0, 300.0).easing(Easing::CubicOut);
//! assert_eq!(fade.sample(0.0).value, 0.0);
//! assert!(fade.sample(150.0).value > 0.5); // ease-out: fast start
//! assert_eq!(fade.sample(300.0).phase, Phase::Finished);
//!
//! // The same motion as CSS keyframes for the browser to run.
//! let pulse: Keyframes<f64> = Keyframes::new("pulse")
//!     .stop(0.0, 1.0)
//!     .stop_eased(0.5, 1.1, Easing::SineInOut)
//!     .stop(1.0, 1.0);
//! assert!((pulse.sample(0.25) - 1.05).abs() < 1e-9);
//! assert!(pulse.to_css("scale", |v| v.to_string()).contains("@keyframes pulse"));
//! ```

pub mod color;
pub mod easing;
pub mod keyframes;
pub mod lerp;
pub mod motion;
pub mod player;
pub mod spring;
pub mod timeline;
pub mod transform;
pub mod tween;

mod format;

pub use color::Color;
pub use easing::{CubicBezier, Easing, JumpTerm};
pub use keyframes::{AnimationCss, CssKeyframes, Keyframe, Keyframes, Transition, transitions_css};
pub use lerp::Lerp;
pub use motion::{
    MotionPreference, REDUCED_MOTION_MEDIA_QUERY, collapse_duration, reduced_motion_css,
};
pub use player::{LoopMode, PlaybackState, Player, PlayerTick};
pub use spring::{Spring, SpringValue};
pub use timeline::{StaggerFrom, Timeline, Track, stagger_offsets};
pub use transform::{Point, Rect, Transform, flip_invert};
pub use tween::{Direction, FillMode, Phase, Repeat, Sample, Tween};

#[cfg(all(feature = "rediv", target_arch = "wasm32"))]
mod bridge;

#[cfg(all(feature = "rediv", target_arch = "wasm32"))]
pub use bridge::{
    FrameLoop, bind_tween_to_state, drive, drive_estimated, inject_animation, inject_css,
    inject_css_keyframes, inject_keyframes, use_tween,
};
