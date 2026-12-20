use rediv_animation::{
    AnimationCss, Color, CssKeyframes, Direction, Easing, FillMode, Keyframes, MotionPreference,
    Phase, Point, Repeat, Transition, Tween, transitions_css,
};

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "expected {expected}, got {actual}"
    );
}

fn linear(from: f64, to: f64, duration_ms: f64) -> Tween<f64> {
    Tween::new(from, to, duration_ms).easing(Easing::Linear)
}

#[test]
fn tween_basic_sampling() {
    let tween = linear(0.0, 100.0, 200.0);
    let start = tween.sample(0.0);
    close(start.value, 0.0);
    assert_eq!(start.phase, Phase::Running);
    close(tween.sample(50.0).value, 25.0);
    close(tween.sample(50.0).progress, 0.25);
    let end = tween.sample(200.0);
    close(end.value, 100.0);
    assert_eq!(end.phase, Phase::Finished);
    close(tween.sample(10_000.0).value, 100.0);
    assert_eq!(tween.total_duration_ms(), Some(200.0));
    assert!(tween.is_finished_at(200.0));
    assert!(!tween.is_finished_at(199.0));
}

#[test]
fn tween_delay_and_pending() {
    let tween = linear(10.0, 20.0, 100.0).delay(50.0);
    let pending = tween.sample(25.0);
    assert_eq!(pending.phase, Phase::Pending);
    close(pending.value, 10.0);
    close(tween.sample(-100.0).value, 10.0);
    assert_eq!(tween.sample(-100.0).phase, Phase::Pending);
    close(tween.sample(100.0).value, 15.0);
    assert_eq!(tween.total_duration_ms(), Some(150.0));
}

#[test]
fn tween_easing_applies() {
    let tween = Tween::new(0.0, 1.0, 100.0).easing(Easing::QuadIn);
    close(tween.value_at(50.0), 0.25);
}

#[test]
fn tween_repeat_count() {
    let tween = linear(0.0, 1.0, 100.0).repeat(Repeat::Count(3));
    assert_eq!(tween.total_duration_ms(), Some(300.0));
    let second = tween.sample(150.0);
    assert_eq!(second.iteration, 1);
    close(second.value, 0.5);
    close(second.progress, 0.5);
    assert_eq!(tween.sample(299.0).phase, Phase::Running);
    let done = tween.sample(300.0);
    assert_eq!(done.phase, Phase::Finished);
    assert_eq!(done.iteration, 2);
    close(done.value, 1.0);
    // Count(0) behaves as one iteration.
    assert_eq!(
        linear(0.0, 1.0, 100.0)
            .repeat(Repeat::Count(0))
            .total_duration_ms(),
        Some(100.0)
    );
}

#[test]
fn tween_repeat_infinite_never_finishes() {
    let tween = linear(0.0, 1.0, 100.0).repeat(Repeat::Infinite);
    assert_eq!(tween.total_duration_ms(), None);
    let late = tween.sample(1_000_050.0);
    assert_eq!(late.phase, Phase::Running);
    assert_eq!(late.iteration, 10_000);
    close(late.value, 0.5);
    close(late.progress, 0.5); // within-iteration for infinite
}

#[test]
fn tween_directions() {
    let reverse = linear(0.0, 100.0, 100.0).direction(Direction::Reverse);
    close(reverse.value_at(0.0), 100.0);
    close(reverse.value_at(25.0), 75.0);
    close(reverse.value_at(100.0), 0.0);

    let yoyo = linear(0.0, 100.0, 100.0)
        .yoyo(true)
        .repeat(Repeat::Count(2));
    close(yoyo.value_at(50.0), 50.0);
    close(yoyo.value_at(150.0), 50.0); // on the way back
    close(yoyo.value_at(200.0), 0.0); // ends where it started
    assert_eq!(yoyo.sample(200.0).phase, Phase::Finished);

    let alternate_reverse = linear(0.0, 100.0, 100.0)
        .direction(Direction::AlternateReverse)
        .repeat(Repeat::Count(2));
    close(alternate_reverse.value_at(0.0), 100.0);
    close(alternate_reverse.value_at(200.0), 100.0);
}

#[test]
fn tween_zero_duration_is_instant() {
    let tween = linear(0.0, 5.0, 0.0).delay(10.0);
    assert_eq!(tween.sample(5.0).phase, Phase::Pending);
    let done = tween.sample(10.0);
    assert_eq!(done.phase, Phase::Finished);
    close(done.value, 5.0);
}

#[test]
fn tween_over_other_value_types() {
    let point =
        Tween::new(Point::new(0.0, 0.0), Point::new(10.0, 20.0), 100.0).easing(Easing::Linear);
    assert_eq!(point.value_at(50.0), Point::new(5.0, 10.0));

    let color = Tween::new(Color::BLACK, Color::WHITE, 100.0).easing(Easing::Linear);
    assert_eq!(color.value_at(50.0), Color::rgb(128, 128, 128));

    let pair = Tween::new((0.0, 100.0), (100.0, 0.0), 100.0).easing(Easing::Linear);
    assert_eq!(pair.value_at(25.0), (25.0, 75.0));
}

#[test]
fn tween_respecting_reduced_motion() {
    let tween = linear(0.0, 100.0, 500.0)
        .delay(100.0)
        .yoyo(true)
        .repeat(Repeat::Infinite);
    let reduced = tween.clone().respecting(MotionPreference::Reduced);
    assert_eq!(reduced.total_duration_ms(), Some(0.0));
    close(reduced.value_at(0.0), 100.0); // end state, immediately
    assert_eq!(reduced.sample(0.0).phase, Phase::Finished);

    let full = tween.respecting(MotionPreference::Full);
    assert_eq!(full.total_duration_ms(), None);
}

#[test]
fn keyframes_sampling_with_segment_easing() {
    let track = Keyframes::new("grow")
        .stop(0.0, 0.0)
        .stop_eased(0.5, 100.0, Easing::QuadIn)
        .stop(1.0, 200.0);
    close(track.sample(0.0), 0.0);
    close(track.sample(0.25), 50.0); // linear first segment
    close(track.sample(0.5), 100.0);
    close(track.sample(0.75), 125.0); // quad-in second segment
    close(track.sample(1.0), 200.0);
    close(track.sample(2.0), 200.0); // clamped
}

#[test]
fn keyframes_sorted_and_replaced() {
    let mut track = Keyframes::new("x").stop(1.0, 10.0).stop(0.0, 0.0);
    track.push(rediv_animation::Keyframe::new(0.0, 5.0));
    assert_eq!(track.stops().len(), 2);
    close(track.sample(0.0), 5.0);
    close(track.sample(0.5), 7.5);
    // Holds end values outside the stop range.
    let partial = Keyframes::new("y").stop(0.25, 1.0).stop(0.75, 2.0);
    close(partial.sample(0.0), 1.0);
    close(partial.sample(1.0), 2.0);
}

#[test]
#[should_panic(expected = "empty track")]
fn keyframes_empty_sample_panics() {
    let track: Keyframes<f64> = Keyframes::new("empty");
    let _ = track.sample(0.5);
}

#[test]
fn keyframes_driven_by_tween_timing() {
    let track = Keyframes::new("fade").stop(0.0, 0.0).stop(1.0, 1.0);
    let timing = Tween::new(0.0, 1.0, 100.0)
        .delay(50.0)
        .yoyo(true)
        .repeat(Repeat::Count(2));
    close(track.sample_at(&timing, 0.0), 0.0); // pending
    close(track.sample_at(&timing, 100.0), 0.5);
    close(track.sample_at(&timing, 200.0), 0.5); // yoyo return leg
    close(track.sample_at(&timing, 250.0), 0.0); // finished back at start
}

#[test]
fn keyframes_css_output() {
    let track = Keyframes::new("fade-in")
        .stop(0.0, 0.0)
        .stop_eased(0.5, 0.8, Easing::CubicOut)
        .stop(1.0, 1.0);
    let css = track.to_css("opacity", |value| value.to_string());
    assert_eq!(
        css,
        "@keyframes fade-in {\n  0% { opacity: 0; }\n  50% { opacity: 0.8; animation-timing-function: cubic-bezier(0.33, 1, 0.68, 1); }\n  100% { opacity: 1; }\n}"
    );
}

#[test]
fn css_keyframes_multi_property() {
    let css = CssKeyframes::new("slide")
        .stop(1.0, [("opacity", "1"), ("transform", "none")])
        .stop_eased(
            0.0,
            [("opacity", "0"), ("transform", "translateY(8px)")],
            Easing::EASE_OUT,
        )
        .to_css();
    assert_eq!(
        css,
        "@keyframes slide {\n  0% { opacity: 0; transform: translateY(8px); animation-timing-function: ease-out; }\n  100% { opacity: 1; transform: none; }\n}"
    );
}

#[test]
fn animation_shorthand_css() {
    let animation = AnimationCss::new("fade-in", 300.0)
        .easing(Easing::EASE_OUT)
        .delay(100.0);
    assert_eq!(
        animation.to_css(),
        "fade-in 300ms ease-out 100ms 1 normal both"
    );

    let tween = linear(0.0, 1.0, 1500.0)
        .repeat(Repeat::Infinite)
        .direction(Direction::Alternate)
        .fill(FillMode::Forwards);
    assert_eq!(
        AnimationCss::from_tween("pulse", &tween).to_css(),
        "pulse 1.5s linear 0ms infinite alternate forwards"
    );
}

#[test]
fn transition_shorthand_css() {
    let single = Transition::new("opacity", 200.0).easing(Easing::EASE_OUT);
    assert_eq!(single.to_css(), "opacity 200ms ease-out 0ms");

    let joined = transitions_css(&[
        Transition::new("opacity", 200.0),
        Transition::new("transform", 300.0)
            .easing(Easing::CubicOut)
            .delay(50.0),
    ]);
    assert_eq!(
        joined,
        "opacity 200ms ease 0ms, transform 300ms cubic-bezier(0.33, 1, 0.68, 1) 50ms"
    );
}
