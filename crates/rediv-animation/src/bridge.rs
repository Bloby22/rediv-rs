//! Rediv runtime integration (wasm32 + `rediv` feature).
//!
//! Rediv does not re-export web-sys/wasm-bindgen, so this bridge uses
//! only the runtime's public surface:
//!
//! - CSS injection through `rediv::runtime::css::inject_style`
//!   ([`inject_css`], [`inject_keyframes`], [`inject_animation`]).
//! - Frame loops through `rediv::runtime::scheduler::schedule`, which
//!   the runtime itself backs with `requestAnimationFrame`
//!   ([`drive`], [`drive_estimated`]).
//!
//! There is no public clock in the runtime either, so [`drive`] takes
//! a caller-supplied `now_ms` closure (wire it to `performance.now()`
//! however your app reaches the browser), and [`drive_estimated`]
//! approximates time as 60fps frame counts for apps that cannot.
//! The estimated clock drifts on 120Hz displays (runs ~2x fast) and
//! under tab throttling; prefer [`drive`] when you have a real clock.
//!
//! This module is compile-checked for wasm32 but, like the rest of the
//! crate's browser side, not exercised by native tests.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use rediv::runtime::{State, css, scheduler, use_effect, use_ref, use_state};

use crate::keyframes::{AnimationCss, CssKeyframes, Keyframes};
use crate::lerp::Lerp;
use crate::tween::{Phase, Tween};

/// Inject (or replace) a `<style id="...">` element with `css`.
pub fn inject_css(id: &str, css_text: &str) -> Result<(), String> {
    css::inject_style(id, css_text).map_err(|error| format!("inject_style failed: {error:?}"))
}

/// Inject a typed keyframe track as `@keyframes` for one property.
pub fn inject_keyframes<T: Lerp>(
    id: &str,
    keyframes: &Keyframes<T>,
    property: &str,
    format_value: impl Fn(&T) -> String,
) -> Result<(), String> {
    inject_css(id, &keyframes.to_css(property, format_value))
}

/// Inject raw-declaration `@keyframes`.
pub fn inject_css_keyframes(id: &str, keyframes: &CssKeyframes) -> Result<(), String> {
    inject_css(id, &keyframes.to_css())
}

/// Inject `@keyframes` plus a rule applying it:
/// `selector { animation: <shorthand>; }`.
pub fn inject_animation(
    id: &str,
    keyframes_css: &str,
    selector: &str,
    animation: &AnimationCss,
) -> Result<(), String> {
    inject_css(
        id,
        &format!(
            "{keyframes_css}\n{selector} {{ animation: {}; }}",
            animation.to_css()
        ),
    )
}

/// Handle to a running frame loop. Dropping it (or calling
/// [`cancel`](FrameLoop::cancel)) stops the loop after the current
/// frame; keep it alive for as long as the animation should run.
pub struct FrameLoop {
    cancelled: Rc<Cell<bool>>,
    running: Rc<Cell<bool>>,
}

impl FrameLoop {
    pub fn cancel(&self) {
        self.cancelled.set(true);
    }

    pub fn is_running(&self) -> bool {
        self.running.get() && !self.cancelled.get()
    }
}

impl Drop for FrameLoop {
    fn drop(&mut self) {
        self.cancelled.set(true);
    }
}

struct DriveState<F, C> {
    on_frame: F,
    clock: C,
    start_ms: f64,
    cancelled: Rc<Cell<bool>>,
    running: Rc<Cell<bool>>,
}

fn schedule_next<F, C>(state: Rc<RefCell<DriveState<F, C>>>)
where
    F: FnMut(f64) -> bool + 'static,
    C: Fn() -> f64 + 'static,
{
    scheduler::schedule(move || {
        let (keep_going, cancelled) = {
            let mut state = state.borrow_mut();
            if state.cancelled.get() {
                state.running.set(false);
                return;
            }
            let elapsed_ms = (state.clock)() - state.start_ms;
            let keep_going = (state.on_frame)(elapsed_ms);
            (keep_going, state.cancelled.get())
        };
        if keep_going && !cancelled {
            schedule_next(state);
        } else {
            state.borrow().running.set(false);
        }
    });
}

/// Run `on_frame(elapsed_ms)` once per animation frame until it
/// returns `false` or the returned [`FrameLoop`] is cancelled/dropped.
/// `clock` returns monotonic milliseconds (e.g. `performance.now()`).
pub fn drive<F, C>(on_frame: F, clock: C) -> FrameLoop
where
    F: FnMut(f64) -> bool + 'static,
    C: Fn() -> f64 + 'static,
{
    let cancelled = Rc::new(Cell::new(false));
    let running = Rc::new(Cell::new(true));
    let start_ms = clock();
    let state = Rc::new(RefCell::new(DriveState {
        on_frame,
        clock,
        start_ms,
        cancelled: cancelled.clone(),
        running: running.clone(),
    }));
    schedule_next(state);
    FrameLoop { cancelled, running }
}

/// [`drive`] with an estimated 60fps clock (elapsed = frames ×
/// 1000/60ms). See the module docs for the drift caveats.
pub fn drive_estimated<F>(on_frame: F) -> FrameLoop
where
    F: FnMut(f64) -> bool + 'static,
{
    let frames = Rc::new(Cell::new(0_u64));
    drive(on_frame, move || {
        let frame = frames.get();
        frames.set(frame + 1);
        frame as f64 * (1000.0 / 60.0)
    })
}

/// Drive a tween into a component's hook [`State`], re-rendering each
/// frame, stopping when the tween finishes. Infinite tweens run until
/// the returned handle is cancelled/dropped.
pub fn bind_tween_to_state<T, C>(state: &State<T>, tween: Tween<T>, clock: C) -> FrameLoop
where
    T: Lerp + 'static,
    C: Fn() -> f64 + 'static,
{
    let state = state.clone();
    drive(
        move |elapsed_ms| {
            let sample = tween.sample(elapsed_ms);
            let finished = sample.phase == Phase::Finished;
            state.set(sample.value);
            !finished
        },
        clock,
    )
}

/// Hook form of [`bind_tween_to_state`] with the estimated clock:
/// returns a [`State`] holding the tween's current value, updated per
/// frame until the tween finishes.
///
/// Consumes hook slots (`use_state`, `use_ref`, `use_effect`), so call
/// it unconditionally in the same order every render, with the same
/// tween — later renders do not restart or retarget the animation.
/// The runtime has no unmount cleanup, so prefer finite tweens here;
/// use [`bind_tween_to_state`] when you need a cancel handle.
pub fn use_tween<T>(tween: Tween<T>) -> State<T>
where
    T: Lerp + 'static,
{
    let initial = tween.value_at(0.0);
    let state = use_state(move || initial);
    let handle_slot = use_ref(None::<FrameLoop>);
    let state_for_effect = state.clone();
    use_effect(move || {
        let frames = Rc::new(Cell::new(0_u64));
        let handle = bind_tween_to_state(&state_for_effect, tween, move || {
            let frame = frames.get();
            frames.set(frame + 1);
            frame as f64 * (1000.0 / 60.0)
        });
        *handle_slot.borrow_mut() = Some(handle);
    });
    state
}
