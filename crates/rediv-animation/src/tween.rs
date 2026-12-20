//! Tweens: interpolate a value over time with delay, easing, repeats
//! and direction. Sampling is a pure function of elapsed milliseconds
//! — the caller supplies time (a frame loop, a test, a
//! [`Player`](crate::Player)), so nothing here reads a clock.

use crate::easing::Easing;
use crate::lerp::Lerp;
use crate::motion::MotionPreference;

/// How many times a tween plays. `Count(n)` is the total number of
/// iterations (CSS `animation-iteration-count` semantics), so
/// `Count(3)` plays three times; `Count(0)` is treated as `Count(1)`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Repeat {
    #[default]
    Once,
    Count(u32),
    Infinite,
}

impl Repeat {
    /// Total iterations, or `None` for infinite.
    pub fn iterations(self) -> Option<u64> {
        match self {
            Repeat::Once => Some(1),
            Repeat::Count(count) => Some(u64::from(count.max(1))),
            Repeat::Infinite => None,
        }
    }

    /// CSS `animation-iteration-count` text.
    pub fn to_css(self) -> String {
        match self {
            Repeat::Infinite => "infinite".to_string(),
            Repeat::Once => "1".to_string(),
            Repeat::Count(count) => count.max(1).to_string(),
        }
    }
}

/// Playback direction per iteration (CSS `animation-direction`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Direction {
    #[default]
    Normal,
    Reverse,
    /// Forward, then backward, alternating (a.k.a. yoyo).
    Alternate,
    /// Backward first, then forward, alternating.
    AlternateReverse,
}

impl Direction {
    pub fn to_css(self) -> &'static str {
        match self {
            Direction::Normal => "normal",
            Direction::Reverse => "reverse",
            Direction::Alternate => "alternate",
            Direction::AlternateReverse => "alternate-reverse",
        }
    }

    /// Whether iteration `iteration` (0-based) plays backwards.
    pub fn is_reversed(self, iteration: u64) -> bool {
        match self {
            Direction::Normal => false,
            Direction::Reverse => true,
            Direction::Alternate => iteration % 2 == 1,
            Direction::AlternateReverse => iteration % 2 == 0,
        }
    }
}

/// Which end states apply outside the active interval
/// (CSS `animation-fill-mode`). This affects generated CSS; Rust
/// sampling always returns a value (the start state while pending,
/// the end state once finished), i.e. it behaves like `Both`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FillMode {
    None,
    Forwards,
    Backwards,
    #[default]
    Both,
}

impl FillMode {
    pub fn to_css(self) -> &'static str {
        match self {
            FillMode::None => "none",
            FillMode::Forwards => "forwards",
            FillMode::Backwards => "backwards",
            FillMode::Both => "both",
        }
    }
}

/// Where a sample sits in the tween's life.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Phase {
    /// Still inside the delay; value is the first frame.
    Pending,
    Running,
    /// All iterations done; value is the final frame. Never reached
    /// by infinite tweens.
    Finished,
}

/// One sampled instant of a tween.
#[derive(Clone, Debug, PartialEq)]
pub struct Sample<T> {
    pub value: T,
    pub phase: Phase,
    /// Overall progress `0.0..=1.0` across delay + all iterations.
    /// For infinite tweens this is the current iteration's progress.
    pub progress: f64,
    /// Directed progress within the current iteration, before easing
    /// (`0` = `from` end, `1` = `to` end, already direction-adjusted).
    pub iteration_progress: f64,
    /// Current iteration, 0-based.
    pub iteration: u64,
}

/// Interpolate from `from` to `to` over `duration_ms`.
///
/// ```rust
/// use rediv_animation::{Easing, Phase, Tween};
///
/// let fade = Tween::new(0.0, 1.0, 200.0).easing(Easing::Linear);
/// assert_eq!(fade.sample(0.0).value, 0.0);
/// assert_eq!(fade.sample(100.0).value, 0.5);
/// assert_eq!(fade.sample(250.0).phase, Phase::Finished);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Tween<T> {
    pub from: T,
    pub to: T,
    pub duration_ms: f64,
    pub delay_ms: f64,
    pub easing: Easing,
    pub repeat: Repeat,
    pub direction: Direction,
    pub fill: FillMode,
}

impl<T: Lerp> Tween<T> {
    /// A tween with CSS-like defaults: no delay, `ease` timing, plays
    /// once, normal direction, fill both. Negative durations/delays
    /// are clamped to `0` when sampling.
    pub fn new(from: T, to: T, duration_ms: f64) -> Self {
        Self {
            from,
            to,
            duration_ms,
            delay_ms: 0.0,
            easing: Easing::default(),
            repeat: Repeat::Once,
            direction: Direction::Normal,
            fill: FillMode::Both,
        }
    }

    pub fn delay(mut self, delay_ms: f64) -> Self {
        self.delay_ms = delay_ms;
        self
    }

    pub fn easing(mut self, easing: Easing) -> Self {
        self.easing = easing;
        self
    }

    pub fn repeat(mut self, repeat: Repeat) -> Self {
        self.repeat = repeat;
        self
    }

    pub fn direction(mut self, direction: Direction) -> Self {
        self.direction = direction;
        self
    }

    /// Yoyo playback: alternate direction each iteration. Combine with
    /// [`repeat`](Tween::repeat) for a ping-pong loop.
    pub fn yoyo(mut self, enabled: bool) -> Self {
        self.direction = if enabled {
            Direction::Alternate
        } else {
            Direction::Normal
        };
        self
    }

    pub fn fill(mut self, fill: FillMode) -> Self {
        self.fill = fill;
        self
    }

    /// Apply a reduced-motion preference: under
    /// [`MotionPreference::Reduced`] the tween collapses to an instant
    /// jump to its `to` value (no delay, one normal iteration), so the
    /// end state is identical, just without the movement.
    pub fn respecting(mut self, preference: MotionPreference) -> Self {
        if preference.is_reduced() {
            self.duration_ms = 0.0;
            self.delay_ms = 0.0;
            self.repeat = Repeat::Once;
            self.direction = Direction::Normal;
        }
        self
    }

    /// Delay + all iterations, or `None` when repeating forever.
    pub fn total_duration_ms(&self) -> Option<f64> {
        let iterations = self.repeat.iterations()? as f64;
        Some(self.delay_ms.max(0.0) + self.duration_ms.max(0.0) * iterations)
    }

    pub fn is_finished_at(&self, elapsed_ms: f64) -> bool {
        self.sample(elapsed_ms).phase == Phase::Finished
    }

    /// Just the interpolated value at `elapsed_ms`.
    pub fn value_at(&self, elapsed_ms: f64) -> T {
        self.sample(elapsed_ms).value
    }

    /// Sample at `elapsed_ms` milliseconds after the tween's start
    /// (delay included). Negative elapsed is before the start and
    /// samples as [`Phase::Pending`] with the first frame's value.
    ///
    /// Direction is applied first and easing second, matching CSS
    /// Animations: on a reversed iteration an `ease-out` curve
    /// therefore feels like ease-in relative to the motion.
    pub fn sample(&self, elapsed_ms: f64) -> Sample<T> {
        let delay = self.delay_ms.max(0.0);
        let duration = self.duration_ms.max(0.0);
        let elapsed = elapsed_ms;

        if elapsed < delay {
            return self.frame(Phase::Pending, 0, 0.0, 0.0);
        }
        let local = elapsed - delay;

        // Zero-duration: completes the instant the delay ends, landing
        // on the final directed frame.
        if duration == 0.0 {
            let last = self.repeat.iterations().map_or(0, |count| count - 1);
            return self.frame(Phase::Finished, last, 1.0, 1.0);
        }

        let iterations = self.repeat.iterations();
        if let Some(count) = iterations {
            if local >= duration * count as f64 {
                return self.frame(Phase::Finished, count - 1, 1.0, 1.0);
            }
        }

        let iteration = (local / duration).floor() as u64;
        let within = (local - iteration as f64 * duration) / duration;
        let progress = match iterations {
            Some(count) => (delay + local) / (delay + duration * count as f64),
            None => within,
        };
        self.frame(Phase::Running, iteration, within, progress)
    }

    /// Build a sample for iteration `iteration` at raw (undirected)
    /// within-iteration progress `within`.
    fn frame(&self, phase: Phase, iteration: u64, within: f64, progress: f64) -> Sample<T> {
        let directed = if self.direction.is_reversed(iteration) {
            1.0 - within
        } else {
            within
        };
        let eased = self.easing.apply(directed);
        Sample {
            value: self.from.lerp(&self.to, eased),
            phase,
            progress: progress.clamp(0.0, 1.0),
            iteration_progress: directed,
            iteration,
        }
    }
}
