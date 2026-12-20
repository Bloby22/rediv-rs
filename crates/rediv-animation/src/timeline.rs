//! Timelines: several tweens of the same value type, placed in
//! parallel, in sequence, or staggered, sampled together at one time.
//!
//! Tracks are homogeneous (`Timeline<T>` animates one `T` per track,
//! e.g. opacity for a list of items). For mixed properties, run one
//! timeline per property or sample individual tweens from a shared
//! [`Player`](crate::Player) position.

use crate::lerp::Lerp;
use crate::tween::{Phase, Sample, Tween};

/// One named tween placed at `offset_ms` in a [`Timeline`].
/// The tween's own delay adds on top of the offset.
#[derive(Clone, Debug, PartialEq)]
pub struct Track<T> {
    pub name: String,
    pub offset_ms: f64,
    pub tween: Tween<T>,
}

impl<T: Lerp> Track<T> {
    pub fn new(name: impl Into<String>, offset_ms: f64, tween: Tween<T>) -> Self {
        Self {
            name: name.into(),
            offset_ms,
            tween,
        }
    }

    /// Offset + delay + all iterations, `None` if infinite.
    pub fn end_ms(&self) -> Option<f64> {
        Some(self.offset_ms.max(0.0) + self.tween.total_duration_ms()?)
    }

    pub fn sample(&self, elapsed_ms: f64) -> Sample<T> {
        self.tween.sample(elapsed_ms - self.offset_ms)
    }
}

/// Where a stagger wave starts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StaggerFrom {
    #[default]
    Start,
    End,
    /// Middle item first, spreading outward.
    Center,
}

/// Delay offsets for `count` items staggered by `each_ms`:
/// `stagger_offsets(4, 50.0, StaggerFrom::Start)` is
/// `[0, 50, 100, 150]`.
pub fn stagger_offsets(count: usize, each_ms: f64, from: StaggerFrom) -> Vec<f64> {
    (0..count)
        .map(|index| {
            let steps = match from {
                StaggerFrom::Start => index as f64,
                StaggerFrom::End => (count - 1 - index) as f64,
                StaggerFrom::Center => {
                    let center = (count as f64 - 1.0) / 2.0;
                    (index as f64 - center).abs()
                }
            };
            steps * each_ms
        })
        .collect()
}

/// A set of tracks sampled together.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Timeline<T> {
    tracks: Vec<Track<T>>,
}

impl<T: Lerp> Timeline<T> {
    pub fn new() -> Self {
        Self { tracks: Vec::new() }
    }

    /// All tweens start together (their own delays still apply).
    /// Tracks are named by index: `"0"`, `"1"`, ...
    pub fn parallel(tweens: Vec<Tween<T>>) -> Self {
        let mut timeline = Self::new();
        for (index, tween) in tweens.into_iter().enumerate() {
            timeline.push(index.to_string(), 0.0, tween);
        }
        timeline
    }

    /// Each tween starts when the previous one finishes. A tween after
    /// an infinite tween never starts (its offset is infinite and it
    /// always samples as pending).
    pub fn sequence(tweens: Vec<Tween<T>>) -> Self {
        let mut timeline = Self::new();
        for (index, tween) in tweens.into_iter().enumerate() {
            timeline.push_after_previous(index.to_string(), tween);
        }
        timeline
    }

    /// The same tween shape for `count` items, each delayed by
    /// `each_ms` more than the previous (see [`StaggerFrom`]).
    /// `make` receives the item index.
    pub fn stagger(
        count: usize,
        each_ms: f64,
        from: StaggerFrom,
        make: impl Fn(usize) -> Tween<T>,
    ) -> Self {
        let offsets = stagger_offsets(count, each_ms, from);
        let mut timeline = Self::new();
        for (index, offset) in offsets.into_iter().enumerate() {
            timeline.push(index.to_string(), offset, make(index));
        }
        timeline
    }

    pub fn push(&mut self, name: impl Into<String>, offset_ms: f64, tween: Tween<T>) {
        self.tracks.push(Track::new(name, offset_ms, tween));
    }

    /// Place `tween` right after the latest-ending existing track
    /// (at time 0 when the timeline is empty).
    pub fn push_after_previous(&mut self, name: impl Into<String>, tween: Tween<T>) {
        let offset = self.total_duration_ms().unwrap_or(f64::INFINITY);
        self.push(name, offset, tween);
    }

    pub fn tracks(&self) -> &[Track<T>] {
        &self.tracks
    }

    /// When the last track finishes; `None` if any track is infinite,
    /// `Some(0.0)` for an empty timeline.
    pub fn total_duration_ms(&self) -> Option<f64> {
        let mut end = 0.0_f64;
        for track in &self.tracks {
            end = end.max(track.end_ms()?);
        }
        Some(end)
    }

    pub fn is_finished_at(&self, elapsed_ms: f64) -> bool {
        match self.total_duration_ms() {
            Some(total) => elapsed_ms >= total,
            None => false,
        }
    }

    /// Sample every track at `elapsed_ms`, in track order.
    pub fn sample(&self, elapsed_ms: f64) -> Vec<(&str, Sample<T>)> {
        self.tracks
            .iter()
            .map(|track| (track.name.as_str(), track.sample(elapsed_ms)))
            .collect()
    }

    /// Just the values at `elapsed_ms`, in track order.
    pub fn values_at(&self, elapsed_ms: f64) -> Vec<T> {
        self.tracks
            .iter()
            .map(|track| track.sample(elapsed_ms).value)
            .collect()
    }

    /// How many tracks are in each phase at `elapsed_ms`:
    /// `(pending, running, finished)`.
    pub fn phase_counts(&self, elapsed_ms: f64) -> (usize, usize, usize) {
        let mut counts = (0, 0, 0);
        for track in &self.tracks {
            match track.sample(elapsed_ms).phase {
                Phase::Pending => counts.0 += 1,
                Phase::Running => counts.1 += 1,
                Phase::Finished => counts.2 += 1,
            }
        }
        counts
    }
}
