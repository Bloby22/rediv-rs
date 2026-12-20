use rediv_animation::{CubicBezier, Easing, JumpTerm};

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-6,
        "expected {expected}, got {actual}"
    );
}

const ALL: &[Easing] = &[
    Easing::Linear,
    Easing::QuadIn,
    Easing::QuadOut,
    Easing::QuadInOut,
    Easing::CubicIn,
    Easing::CubicOut,
    Easing::CubicInOut,
    Easing::QuartIn,
    Easing::QuartOut,
    Easing::QuartInOut,
    Easing::SineIn,
    Easing::SineOut,
    Easing::SineInOut,
    Easing::ExpoIn,
    Easing::ExpoOut,
    Easing::ExpoInOut,
    Easing::CircIn,
    Easing::CircOut,
    Easing::CircInOut,
    Easing::BackIn,
    Easing::BackOut,
    Easing::BackInOut,
    Easing::ElasticIn,
    Easing::ElasticOut,
    Easing::ElasticInOut,
    Easing::BounceIn,
    Easing::BounceOut,
    Easing::BounceInOut,
    Easing::EASE,
    Easing::steps(4),
];

#[test]
fn every_easing_hits_the_endpoints() {
    for easing in ALL {
        close(easing.apply(0.0), 0.0);
        close(easing.apply(1.0), 1.0);
    }
}

#[test]
fn inputs_are_clamped() {
    close(Easing::QuadIn.apply(-0.5), 0.0);
    close(Easing::QuadIn.apply(1.5), 1.0);
}

#[test]
fn polynomial_curves_have_known_midpoints() {
    close(Easing::Linear.apply(0.3), 0.3);
    close(Easing::QuadIn.apply(0.5), 0.25);
    close(Easing::QuadOut.apply(0.5), 0.75);
    close(Easing::CubicIn.apply(0.5), 0.125);
    close(Easing::CubicOut.apply(0.5), 0.875);
    close(Easing::QuartIn.apply(0.5), 0.0625);
    close(Easing::QuadInOut.apply(0.25), 0.125);
    close(Easing::CubicInOut.apply(0.5), 0.5);
    close(Easing::SineInOut.apply(0.5), 0.5);
    close(Easing::ExpoOut.apply(0.5), 1.0 - 2f64.powf(-5.0));
    close(Easing::CircOut.apply(0.5), 0.75f64.sqrt());
}

#[test]
fn in_out_curves_are_symmetric() {
    for easing in [
        Easing::QuadInOut,
        Easing::CubicInOut,
        Easing::QuartInOut,
        Easing::SineInOut,
        Easing::ExpoInOut,
        Easing::CircInOut,
        Easing::BackInOut,
        Easing::ElasticInOut,
        Easing::BounceInOut,
    ] {
        for t in [0.1, 0.3, 0.7, 0.9] {
            close(easing.apply(t) + easing.apply(1.0 - t), 1.0);
        }
    }
}

#[test]
fn back_and_elastic_overshoot() {
    assert!(Easing::BackOut.apply(0.7) > 1.0);
    assert!(Easing::BackIn.apply(0.3) < 0.0);
    assert!(Easing::ElasticOut.apply(0.2) > 1.0);
    assert!(Easing::ElasticIn.apply(0.8) < 0.0);
}

#[test]
fn bounce_stays_in_range_and_touches_down() {
    for i in 0..=100 {
        let value = Easing::BounceOut.apply(i as f64 / 100.0);
        assert!((0.0..=1.0).contains(&value), "bounce out of range: {value}");
    }
    // First touchdown at t = 1/2.75 reaches exactly 1.
    close(Easing::BounceOut.apply(1.0 / 2.75), 1.0);
    close(Easing::BounceIn.apply(0.0), 0.0);
}

#[test]
fn cubic_bezier_solves_css_curves() {
    // Identity curve.
    let identity = CubicBezier::new(0.0, 0.0, 1.0, 1.0);
    close(identity.solve(0.37), 0.37);
    // Symmetric curve passes through the center.
    close(CubicBezier::EASE_IN_OUT.solve(0.5), 0.5);
    // ease-out is ahead of linear mid-way; ease-in behind.
    assert!(CubicBezier::EASE_OUT.solve(0.5) > 0.5);
    assert!(CubicBezier::EASE_IN.solve(0.5) < 0.5);
    // Known value: CSS ease at x=0.5 is about 0.8024.
    assert!((CubicBezier::EASE.solve(0.5) - 0.8024).abs() < 1e-3);
    // Flat-derivative curve exercises the bisection fallback.
    let flat = CubicBezier::new(0.0, 0.9, 0.0, 0.1);
    let y = flat.solve(0.001);
    assert!((0.0..=1.0).contains(&y));
    // x control points clamp to the CSS range, y may overshoot.
    let clamped = CubicBezier::new(-1.0, 1.5, 2.0, -0.5);
    assert_eq!(clamped.x1, 0.0);
    assert_eq!(clamped.x2, 1.0);
    assert_eq!(clamped.y1, 1.5);
}

#[test]
fn steps_jump_terms() {
    let end = Easing::steps(4);
    close(end.apply(0.0), 0.0);
    close(end.apply(0.24), 0.0);
    close(end.apply(0.25), 0.25);
    close(end.apply(0.99), 0.75);
    close(end.apply(1.0), 1.0);

    let start = Easing::steps_with(4, JumpTerm::Start);
    close(start.apply(0.0), 0.25);
    close(start.apply(0.99), 1.0);

    let none = Easing::steps_with(4, JumpTerm::None);
    close(none.apply(0.0), 0.0);
    close(none.apply(0.3), 1.0 / 3.0);
    close(none.apply(0.99), 1.0);

    let both = Easing::steps_with(4, JumpTerm::Both);
    close(both.apply(0.0), 0.2);
    close(both.apply(0.99), 0.8);
    close(both.apply(1.0), 1.0);

    // Degenerate counts do not divide by zero.
    close(Easing::steps(0).apply(0.5), 0.0);
    close(Easing::steps_with(1, JumpTerm::None).apply(0.5), 1.0);
}

#[test]
fn easing_css_text() {
    assert_eq!(Easing::Linear.to_css().unwrap(), "linear");
    assert_eq!(Easing::EASE.to_css().unwrap(), "ease");
    assert_eq!(Easing::EASE_OUT.to_css().unwrap(), "ease-out");
    assert_eq!(
        Easing::cubic_bezier(0.1, 0.2, 0.3, 0.4).to_css().unwrap(),
        "cubic-bezier(0.1, 0.2, 0.3, 0.4)"
    );
    assert_eq!(
        Easing::CubicOut.to_css().unwrap(),
        "cubic-bezier(0.33, 1, 0.68, 1)"
    );
    assert_eq!(Easing::steps(4).to_css().unwrap(), "steps(4, jump-end)");
    assert_eq!(
        Easing::steps_with(1, JumpTerm::Start).to_css().unwrap(),
        "step-start"
    );
    // No CSS equivalent: honest None, linear fallback on request.
    assert_eq!(Easing::BounceOut.to_css(), None);
    assert_eq!(Easing::ElasticOut.to_css(), None);
    assert_eq!(Easing::BounceOut.css_or_linear(), "linear");
}

#[test]
fn easing_named_parsing() {
    assert_eq!(Easing::named("ease-in-out"), Some(Easing::EASE_IN_OUT));
    assert_eq!(Easing::named(" LINEAR "), Some(Easing::Linear));
    assert_eq!(Easing::named("ease-out-cubic"), Some(Easing::CubicOut));
    assert_eq!(Easing::named("bounce-out"), Some(Easing::BounceOut));
    assert_eq!(Easing::named("step-end"), Some(Easing::steps(1)));
    assert_eq!(Easing::named("cubic-bezier(0,0,1,1)"), None);
    assert_eq!(Easing::named("wobbly"), None);
}
