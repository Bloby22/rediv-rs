# rediv-animation

Animation for [Rediv](../../README.md), in pure Rust — no external
dependencies in the core. Everything is a pure function of injected
time (milliseconds supplied by the caller), so the core works and
tests on native targets; the browser side only injects CSS and runs
frame loops.

- **`Easing`** — linear, quad/cubic/quart, sine, expo, circ, back,
  elastic and bounce curves (in/out/in-out, Penner/easings.net
  definitions), a CSS `CubicBezier` solver (Newton + bisection), and
  `steps()` with CSS jump terms. `Easing::named("ease-out-cubic")`
  parses names; `to_css()` emits a timing function (standard
  cubic-bezier approximations; elastic/bounce return `None` because
  CSS cannot express them as one curve).
- **`Tween<T>`** — interpolate any `Lerp` value (`f64`, `f32`,
  `(f64, f64)`, `Point`, `Rect`, `Color`, `Transform`, or your own
  type) with delay, easing, `Repeat` (once / count / infinite),
  `Direction` (normal / reverse / alternate-yoyo / alternate-reverse)
  and `FillMode`. `sample(elapsed_ms)` returns value, phase
  (pending/running/finished), overall and per-iteration progress.
- **`Keyframes<T>` / `CssKeyframes`** — offset stops with per-segment
  easing, sampled in Rust (`sample`, `sample_at` with tween timing)
  or emitted as `@keyframes` CSS. `AnimationCss` and `Transition`
  build the `animation` / `transition` shorthands.
- **`Spring` / `SpringValue`** — damped-oscillator physics
  (semi-implicit Euler, substepped), react-spring-style presets
  (`GENTLE`, `WOBBLY`, `STIFF`, `SLOW`, `MOLASSES`),
  velocity-preserving retargeting, settle detection.
- **`Timeline<T>`** — parallel tracks, sequential chaining, stagger
  waves (`StaggerFrom::Start/End/Center`), total-duration computation,
  sampling all tracks at one time.
- **`Player`** — play/pause/resume/seek/rate (including reverse) and
  loop mode over injected timestamps, with a `just_finished` edge
  signal for completion callbacks.
- **FLIP + transforms** — `flip_invert(first, last)` computes the
  invert transform; `Transform::to_css()` renders
  translate/rotate/scale/skew. `Color` parses `#rgb`/`#rrggbb(aa)`,
  `rgb()`/`rgba()` and a small keyword set, and interpolates per
  channel.
- **Reduced motion** — `MotionPreference`, `Tween::respecting`
  (collapses to the end state), `collapse_duration`, and a ready-made
  `reduced_motion_css(selector)` media-query block. The preference is
  passed in; the core cannot query `prefers-reduced-motion` itself.

```rust
use rediv_animation::{Easing, Phase, Tween};

let fade = Tween::new(0.0, 1.0, 300.0).easing(Easing::CubicOut);
assert_eq!(fade.sample(0.0).value, 0.0);
assert!(fade.sample(150.0).value > 0.5); // ease-out: fast start
assert_eq!(fade.sample(300.0).phase, Phase::Finished);
```

## Rediv integration (wasm32)

With the default `rediv` feature, on wasm32 the bridge uses only the
runtime's public surface (Rediv does not re-export web-sys):

- `inject_css` / `inject_keyframes` / `inject_css_keyframes` /
  `inject_animation` — put generated `@keyframes` + an `animation`
  rule into the page via the runtime's `inject_style`, and let the
  browser run the animation.
- `drive(on_frame, clock)` — call `on_frame(elapsed_ms)` per
  animation frame (the runtime scheduler is backed by
  `requestAnimationFrame`) until it returns `false`; the returned
  `FrameLoop` handle cancels on drop. `clock` is a caller-supplied
  monotonic millisecond source (e.g. `performance.now()`), because
  the runtime exposes no clock. `drive_estimated` approximates time
  as 60fps frame counts instead — it drifts on 120Hz displays
  (~2x fast) and under tab throttling, so prefer `drive` when you
  have a real clock.
- `bind_tween_to_state(state, tween, clock)` — drive a tween into a
  component's hook `State`, re-rendering each frame.
- `use_tween(tween)` — hook form returning a `State` with the current
  value (estimated clock; consumes hook slots, call unconditionally
  in the same order every render; later renders do not restart it).

```rust,ignore
fn card() -> Node {
    let opacity = use_tween(Tween::new(0.0, 1.0, 300.0).easing(Easing::CubicOut));
    el("div").style("opacity", opacity.get().to_string())
}
```

Disable default features (`default-features = false`) for the pure
core with no Rediv dependency; the core works on every target, native
included.

## Example

```sh
cargo run -p rediv-animation --example animation_demo
```

tweens, color/transform interpolation, keyframe CSS, a spring,
stagger, FLIP, the player and reduced motion in one native program.

## Honest limits

- **No clock, no DOM in the core.** Sampling is pure; something else
  (the wasm bridge, your frame loop, a test) supplies time and
  applies values. Nothing here reads `performance.now()` or touches
  elements, and FLIP rects must be measured by the caller.
- **The wasm bridge is compile-checked only.** Native tests cover the
  core; `inject_*`/`drive`/`use_tween` are verified to compile for
  `wasm32-unknown-unknown`, not run in a browser.
- **CSS easings are approximations.** Polynomial/sine/expo/circ/back
  curves map to the standard easings.net cubic-bezier approximations,
  close to but not identical with the Rust curves. Elastic and bounce
  have no CSS timing-function equivalent: `to_css()` returns `None`,
  shorthand builders degrade them to `linear`, and per-segment
  keyframe easings of those kinds are omitted from `@keyframes`
  output. Drive those from Rust sampling instead.
- **Sampling ignores `FillMode`.** Rust sampling always returns a
  value (start state while pending, end state when finished — like
  fill `both`); the fill mode only affects generated CSS.
- **Direction applies before easing**, matching CSS Animations, so an
  ease-out yoyo return leg feels like ease-in. A zero-duration tween
  finishes the instant its delay ends, even with infinite repeat.
- **Springs are numeric, not analytic.** Semi-implicit Euler with
  substeps; very stiff springs at large steps are stable but not
  exact. `step` simulates at most 1s per call.
- **`Timeline<T>` is homogeneous** — one value type per timeline.
  Mixed properties need one timeline per property or individual
  tweens sampled from a shared `Player` position. A track sequenced
  after an infinite track never starts.
- **Transforms are 2D components, not matrices.** No `matrix()`, 3D,
  or transform-origin handling; FLIP math assumes
  `transform-origin: top left`.
- **Color is sRGB channel lerp** with a small keyword set — no
  `hsl()`/`oklch()` parsing, no perceptual blending.
- **`Player` loop mode wraps position only** (no ping-pong; use
  tween direction for yoyo), and looping needs a finite duration.

## License

MIT OR Apache-2.0, like the rest of Rediv.
