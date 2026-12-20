//! Keyframe animations: value stops at offsets, sampled in Rust or
//! emitted as CSS `@keyframes`, plus `animation` / `transition`
//! shorthand builders.

use crate::easing::Easing;
use crate::format;
use crate::lerp::Lerp;
use crate::tween::{Direction, FillMode, Repeat, Tween};

/// One stop in a [`Keyframes`] track. `easing` applies to the segment
/// *starting* at this stop (CSS puts `animation-timing-function`
/// inside a keyframe block the same way).
#[derive(Clone, Debug, PartialEq)]
pub struct Keyframe<T> {
    /// Offset in `0.0..=1.0` (`0.5` = `50%`).
    pub offset: f64,
    pub value: T,
    pub easing: Easing,
}

impl<T> Keyframe<T> {
    pub fn new(offset: f64, value: T) -> Self {
        Self {
            offset: offset.clamp(0.0, 1.0),
            value,
            easing: Easing::Linear,
        }
    }

    pub fn easing(mut self, easing: Easing) -> Self {
        self.easing = easing;
        self
    }
}

/// A named set of keyframe stops over one value type.
///
/// Stops are kept sorted by offset; sampling before the first stop or
/// after the last holds that stop's value (so stops need not include
/// `0.0`/`1.0`, though CSS output is more predictable when they do).
#[derive(Clone, Debug, PartialEq)]
pub struct Keyframes<T> {
    pub name: String,
    stops: Vec<Keyframe<T>>,
}

impl<T: Lerp> Keyframes<T> {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            stops: Vec::new(),
        }
    }

    /// Build from stops in any order.
    pub fn from_stops(name: impl Into<String>, stops: Vec<Keyframe<T>>) -> Self {
        let mut keyframes = Self::new(name);
        for stop in stops {
            keyframes.push(stop);
        }
        keyframes
    }

    /// Add a stop, keeping stops sorted. A stop at an offset that
    /// already exists replaces the earlier one.
    pub fn push(&mut self, stop: Keyframe<T>) {
        match self
            .stops
            .binary_search_by(|existing| existing.offset.total_cmp(&stop.offset))
        {
            Ok(index) => self.stops[index] = stop,
            Err(index) => self.stops.insert(index, stop),
        }
    }

    pub fn stop(mut self, offset: f64, value: T) -> Self {
        self.push(Keyframe::new(offset, value));
        self
    }

    pub fn stop_eased(mut self, offset: f64, value: T, easing: Easing) -> Self {
        self.push(Keyframe::new(offset, value).easing(easing));
        self
    }

    pub fn stops(&self) -> &[Keyframe<T>] {
        &self.stops
    }

    /// Sample at `progress` in `0.0..=1.0` (clamped). Panics if the
    /// track has no stops — an empty animation is a programming error,
    /// not a value.
    pub fn sample(&self, progress: f64) -> T {
        assert!(
            !self.stops.is_empty(),
            "Keyframes::sample on an empty track"
        );
        let progress = progress.clamp(0.0, 1.0);
        let first = &self.stops[0];
        if progress <= first.offset {
            return first.value.clone();
        }
        let last = &self.stops[self.stops.len() - 1];
        if progress >= last.offset {
            return last.value.clone();
        }
        // Find the segment [stops[i], stops[i + 1]) containing progress.
        let index = self.stops.partition_point(|stop| stop.offset <= progress) - 1;
        let from = &self.stops[index];
        let to = &self.stops[index + 1];
        let span = to.offset - from.offset;
        let local = if span <= 0.0 {
            1.0
        } else {
            (progress - from.offset) / span
        };
        from.value.lerp(&to.value, from.easing.apply(local))
    }

    /// A [`Tween`] that plays these keyframes: the tween's `from`/`to`
    /// are the first/last stop values and sampling the keyframes at
    /// the tween's eased progress is left to the caller — prefer
    /// [`sample_at`](Keyframes::sample_at) for the combined form.
    pub fn sample_at(&self, timing: &Tween<f64>, elapsed_ms: f64) -> T {
        // Drive a 0 -> 1 progress tween with linear easing so the
        // per-segment keyframe easings do the shaping; direction,
        // delay and repeats come from `timing`.
        let progress_tween = Tween {
            from: 0.0,
            to: 1.0,
            easing: Easing::Linear,
            ..timing.clone()
        };
        let sample = progress_tween.sample(elapsed_ms);
        self.sample(sample.iteration_progress)
    }

    /// `@keyframes` CSS for one property, formatting each stop value
    /// with `format_value`. Per-segment easings that CSS can express
    /// are emitted as `animation-timing-function` in the stop block;
    /// elastic/bounce segment easings are omitted (the segment then
    /// uses the animation-level timing function — check
    /// [`Easing::to_css`] if that matters).
    pub fn to_css(&self, property: &str, format_value: impl Fn(&T) -> String) -> String {
        let mut css = format!("@keyframes {} {{\n", self.name);
        for stop in &self.stops {
            css.push_str(&format!(
                "  {} {{ {}: {};",
                format::percent(stop.offset),
                property,
                format_value(&stop.value)
            ));
            if let Some(timing) = stop.easing.to_css() {
                if stop.easing != Easing::Linear {
                    css.push_str(&format!(" animation-timing-function: {timing};"));
                }
            }
            css.push_str(" }\n");
        }
        css.push('}');
        css
    }
}

/// One raw-declaration stop: offset, declarations, segment easing.
type CssStop = (f64, Vec<(String, String)>, Option<Easing>);

/// CSS `@keyframes` built from raw declarations, for multi-property
/// stops that a typed [`Keyframes<T>`] cannot express.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CssKeyframes {
    pub name: String,
    stops: Vec<CssStop>,
}

impl CssKeyframes {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            stops: Vec::new(),
        }
    }

    /// Add a stop: `stop(0.5, [("opacity", "0.5"), ("transform", "scale(1.1)")])`.
    /// Stops are sorted by offset in the output.
    pub fn stop<'a>(
        mut self,
        offset: f64,
        declarations: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Self {
        self.stops.push((
            offset.clamp(0.0, 1.0),
            declarations
                .into_iter()
                .map(|(property, value)| (property.to_string(), value.to_string()))
                .collect(),
            None,
        ));
        self
    }

    /// Like [`stop`](CssKeyframes::stop), with a per-segment easing.
    pub fn stop_eased<'a>(
        mut self,
        offset: f64,
        declarations: impl IntoIterator<Item = (&'a str, &'a str)>,
        easing: Easing,
    ) -> Self {
        self.stops.push((
            offset.clamp(0.0, 1.0),
            declarations
                .into_iter()
                .map(|(property, value)| (property.to_string(), value.to_string()))
                .collect(),
            Some(easing),
        ));
        self
    }

    pub fn to_css(&self) -> String {
        let mut stops: Vec<_> = self.stops.iter().collect();
        stops.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut css = format!("@keyframes {} {{\n", self.name);
        for (offset, declarations, easing) in stops {
            let mut block = String::new();
            for (property, value) in declarations {
                block.push_str(&format!("{property}: {value}; "));
            }
            if let Some(timing) = easing.and_then(|easing| easing.to_css()) {
                block.push_str(&format!("animation-timing-function: {timing}; "));
            }
            css.push_str(&format!(
                "  {} {{ {} }}\n",
                format::percent(*offset),
                block.trim_end()
            ));
        }
        css.push('}');
        css
    }
}

/// The CSS `animation` shorthand: name, duration, timing, delay,
/// iteration count, direction and fill mode, in that order.
#[derive(Clone, Debug, PartialEq)]
pub struct AnimationCss {
    pub name: String,
    pub duration_ms: f64,
    pub delay_ms: f64,
    pub easing: Easing,
    pub repeat: Repeat,
    pub direction: Direction,
    pub fill: FillMode,
}

impl AnimationCss {
    pub fn new(name: impl Into<String>, duration_ms: f64) -> Self {
        Self {
            name: name.into(),
            duration_ms,
            delay_ms: 0.0,
            easing: Easing::default(),
            repeat: Repeat::Once,
            direction: Direction::Normal,
            fill: FillMode::Both,
        }
    }

    /// Shorthand matching a tween's timing (the keyframe name is
    /// separate: a tween has values, not a CSS name).
    pub fn from_tween<T>(name: impl Into<String>, tween: &Tween<T>) -> Self {
        Self {
            name: name.into(),
            duration_ms: tween.duration_ms,
            delay_ms: tween.delay_ms,
            easing: tween.easing,
            repeat: tween.repeat,
            direction: tween.direction,
            fill: tween.fill,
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

    pub fn fill(mut self, fill: FillMode) -> Self {
        self.fill = fill;
        self
    }

    /// e.g. `fade-in 300ms ease-out 100ms 1 normal both`.
    /// Elastic/bounce easings degrade to `linear` (see
    /// [`Easing::css_or_linear`]).
    pub fn to_css(&self) -> String {
        format!(
            "{} {} {} {} {} {} {}",
            self.name,
            format::duration_ms(self.duration_ms.max(0.0)),
            self.easing.css_or_linear(),
            format::duration_ms(self.delay_ms.max(0.0)),
            self.repeat.to_css(),
            self.direction.to_css(),
            self.fill.to_css()
        )
    }
}

/// One CSS `transition` shorthand entry.
#[derive(Clone, Debug, PartialEq)]
pub struct Transition {
    pub property: String,
    pub duration_ms: f64,
    pub delay_ms: f64,
    pub easing: Easing,
}

impl Transition {
    pub fn new(property: impl Into<String>, duration_ms: f64) -> Self {
        Self {
            property: property.into(),
            duration_ms,
            delay_ms: 0.0,
            easing: Easing::default(),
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

    /// e.g. `opacity 200ms ease-out 0ms`.
    pub fn to_css(&self) -> String {
        format!(
            "{} {} {} {}",
            self.property,
            format::duration_ms(self.duration_ms.max(0.0)),
            self.easing.css_or_linear(),
            format::duration_ms(self.delay_ms.max(0.0))
        )
    }
}

/// Join several transitions into one `transition` value:
/// `opacity 200ms ease 0ms, transform 300ms ease-out 50ms`.
pub fn transitions_css(transitions: &[Transition]) -> String {
    transitions
        .iter()
        .map(Transition::to_css)
        .collect::<Vec<_>>()
        .join(", ")
}
