//! A playback state machine over an animation's timeline: play,
//! pause, resume, seek and playback rate, driven by injected
//! timestamps (milliseconds from any monotonic clock the caller has —
//! `performance.now()`, a test counter, a frame accumulator).
//!
//! The player owns no values; each frame, ask it for the position and
//! sample your tween/timeline/keyframes there.

use crate::lerp::Lerp;
use crate::tween::Tween;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PlaybackState {
    #[default]
    Idle,
    Playing,
    Paused,
    Finished,
}

/// What happens when playback reaches the end.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LoopMode {
    /// Stop at the end ([`PlaybackState::Finished`]).
    #[default]
    Once,
    /// Wrap back to the start and keep playing. Needs a finite
    /// duration; with an infinite duration it behaves like `Once`
    /// (which then never finishes either).
    Loop,
}

/// The result of advancing a [`Player`] to a timestamp.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlayerTick {
    /// Current position in milliseconds, clamped/wrapped per loop mode.
    pub position_ms: f64,
    pub state: PlaybackState,
    /// `true` only on the tick that crossed into `Finished`, so the
    /// caller can fire a completion callback exactly once.
    pub just_finished: bool,
}

/// Playback control for one animation of `duration_ms`
/// (`None` = infinite, e.g. an infinitely repeating tween).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    duration_ms: Option<f64>,
    state: PlaybackState,
    /// Position when last paused/seeked/started, in ms.
    base_position_ms: f64,
    /// Timestamp at which the current playing stretch began.
    started_at_ms: f64,
    rate: f64,
    loop_mode: LoopMode,
}

impl Player {
    pub fn new(duration_ms: Option<f64>) -> Self {
        Self {
            duration_ms: duration_ms.map(|duration| duration.max(0.0)),
            state: PlaybackState::Idle,
            base_position_ms: 0.0,
            started_at_ms: 0.0,
            rate: 1.0,
            loop_mode: LoopMode::Once,
        }
    }

    /// A player sized to a tween's total duration (delay + repeats).
    pub fn for_tween<T: Lerp>(tween: &Tween<T>) -> Self {
        Self::new(tween.total_duration_ms())
    }

    pub fn with_loop_mode(mut self, loop_mode: LoopMode) -> Self {
        self.loop_mode = loop_mode;
        self
    }

    pub fn state(&self) -> PlaybackState {
        self.state
    }

    pub fn duration_ms(&self) -> Option<f64> {
        self.duration_ms
    }

    pub fn rate(&self) -> f64 {
        self.rate
    }

    pub fn is_playing(&self) -> bool {
        self.state == PlaybackState::Playing
    }

    /// Start or resume playback at timestamp `now_ms`. From
    /// [`PlaybackState::Finished`] this restarts from the beginning
    /// (or from the end when the rate is negative).
    pub fn play(&mut self, now_ms: f64) {
        if self.state == PlaybackState::Playing {
            // Re-anchoring must not jump the position backwards.
            self.base_position_ms = self.raw_position_at(now_ms);
        }
        if self.state == PlaybackState::Finished {
            self.base_position_ms = if self.rate < 0.0 {
                self.duration_ms.unwrap_or(0.0)
            } else {
                0.0
            };
        }
        self.started_at_ms = now_ms;
        self.state = PlaybackState::Playing;
    }

    /// Freeze at the current position.
    pub fn pause(&mut self, now_ms: f64) {
        if self.state == PlaybackState::Playing {
            self.base_position_ms = self.raw_position_at(now_ms);
            self.state = PlaybackState::Paused;
        }
    }

    /// Jump to `position_ms` (clamped to the duration when finite),
    /// keeping the current play/pause state. Seeking a finished player
    /// back inside the timeline leaves it paused there.
    pub fn seek(&mut self, position_ms: f64, now_ms: f64) {
        self.base_position_ms = self.clamp_position(position_ms);
        self.started_at_ms = now_ms;
        if self.state == PlaybackState::Finished || self.state == PlaybackState::Idle {
            self.state = PlaybackState::Paused;
        }
    }

    /// Back to position 0, idle.
    pub fn stop(&mut self) {
        self.state = PlaybackState::Idle;
        self.base_position_ms = 0.0;
    }

    /// Change playback rate (`2.0` = double speed, `-1.0` = reverse,
    /// `0.0` = frozen but still "playing"). Takes effect from `now_ms`
    /// without a position jump.
    pub fn set_rate(&mut self, rate: f64, now_ms: f64) {
        if self.state == PlaybackState::Playing {
            self.base_position_ms = self.raw_position_at(now_ms);
            self.started_at_ms = now_ms;
        }
        self.rate = rate;
    }

    /// Position at `now_ms` without changing state. For loop mode the
    /// position wraps; note this is a pure query — use
    /// [`tick`](Player::tick) in a frame loop so finishing is latched.
    pub fn position_at(&self, now_ms: f64) -> f64 {
        self.normalize(self.raw_position_at(now_ms))
    }

    /// Advance to `now_ms`, latching the finished state (and reporting
    /// `just_finished` once) when playback reaches either end.
    pub fn tick(&mut self, now_ms: f64) -> PlayerTick {
        let raw = self.raw_position_at(now_ms);
        let mut just_finished = false;
        if self.state == PlaybackState::Playing && self.loop_mode == LoopMode::Once {
            let reached_end = match self.duration_ms {
                Some(duration) => {
                    (self.rate > 0.0 && raw >= duration) || (self.rate < 0.0 && raw <= 0.0)
                }
                None => self.rate < 0.0 && raw <= 0.0,
            };
            if reached_end {
                self.state = PlaybackState::Finished;
                self.base_position_ms = self.clamp_position(raw);
                just_finished = true;
            }
        }
        PlayerTick {
            position_ms: self.normalize(raw),
            state: self.state,
            just_finished,
        }
    }

    fn raw_position_at(&self, now_ms: f64) -> f64 {
        if self.state == PlaybackState::Playing {
            self.base_position_ms + (now_ms - self.started_at_ms) * self.rate
        } else {
            self.base_position_ms
        }
    }

    fn clamp_position(&self, position_ms: f64) -> f64 {
        match self.duration_ms {
            Some(duration) => position_ms.clamp(0.0, duration),
            None => position_ms.max(0.0),
        }
    }

    fn normalize(&self, position_ms: f64) -> f64 {
        match (self.loop_mode, self.duration_ms) {
            (LoopMode::Loop, Some(duration)) if duration > 0.0 => position_ms.rem_euclid(duration),
            _ => self.clamp_position(position_ms),
        }
    }
}
