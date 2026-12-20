use rediv_animation::{
    Color, Lerp, MotionPreference, Point, Rect, Transform, collapse_duration, flip_invert,
    reduced_motion_css,
};

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn transform_css_output() {
    assert_eq!(Transform::identity().to_css(), "none");
    assert!(Transform::identity().is_identity());
    assert_eq!(
        Transform::translate(10.0, -4.5).to_css(),
        "translate(10px, -4.5px)"
    );
    assert_eq!(Transform::scale(2.0, 2.0).to_css(), "scale(2)");
    assert_eq!(Transform::scale(2.0, 0.5).to_css(), "scale(2, 0.5)");
    assert_eq!(Transform::rotate(45.0).to_css(), "rotate(45deg)");
    let combined = Transform::translate(1.0, 2.0)
        .with_rotate(30.0)
        .with_scale(1.5, 1.5)
        .with_skew(10.0, 0.0);
    assert_eq!(
        combined.to_css(),
        "translate(1px, 2px) rotate(30deg) scale(1.5) skewX(10deg)"
    );
}

#[test]
fn transform_and_rect_lerp() {
    let mid =
        Transform::identity().lerp(&Transform::translate(100.0, 50.0).with_scale(2.0, 4.0), 0.5);
    assert_eq!(mid, Transform::translate(50.0, 25.0).with_scale(1.5, 2.5));
    // Overshooting t extrapolates.
    close(
        Transform::identity()
            .lerp(&Transform::translate(100.0, 0.0), 1.2)
            .translate_x,
        120.0,
    );

    let rect = Rect::new(0.0, 0.0, 100.0, 50.0).lerp(&Rect::new(10.0, 20.0, 200.0, 100.0), 0.5);
    assert_eq!(rect, Rect::new(5.0, 10.0, 150.0, 75.0));
    assert_eq!(rect.center(), Point::new(80.0, 47.5));
    close(rect.right(), 155.0);
    close(rect.bottom(), 85.0);
}

#[test]
fn flip_invert_math() {
    let first = Rect::new(0.0, 0.0, 100.0, 100.0);
    let last = Rect::new(200.0, 50.0, 50.0, 200.0);
    let invert = flip_invert(first, last);
    close(invert.translate_x, -200.0);
    close(invert.translate_y, -50.0);
    close(invert.scale_x, 2.0);
    close(invert.scale_y, 0.5);
    assert_eq!(invert.to_css(), "translate(-200px, -50px) scale(2, 0.5)");

    // Same rect: identity. Zero-size last: no division by zero.
    assert!(flip_invert(first, first).is_identity());
    let from_hidden = flip_invert(first, Rect::new(10.0, 10.0, 0.0, 0.0));
    close(from_hidden.scale_x, 1.0);
    close(from_hidden.scale_y, 1.0);
}

#[test]
fn color_parse_hex() {
    assert_eq!(Color::parse("#f00"), Some(Color::rgb(255, 0, 0)));
    assert_eq!(Color::parse("#FF8000"), Some(Color::rgb(255, 128, 0)));
    assert_eq!(Color::parse("#ff000080").unwrap().a, 128.0 / 255.0);
    let short_alpha = Color::parse("#f008").unwrap();
    assert_eq!((short_alpha.r, short_alpha.g, short_alpha.b), (255, 0, 0));
    close(short_alpha.a, 0x88 as f64 / 255.0);
    assert_eq!(Color::parse("#ff"), None);
    assert_eq!(Color::parse("#gggggg"), None);
    assert_eq!(Color::parse(""), None);
}

#[test]
fn color_parse_functional_and_keywords() {
    assert_eq!(
        Color::parse("rgb(10, 20, 30)"),
        Some(Color::rgb(10, 20, 30))
    );
    assert_eq!(
        Color::parse("rgba(10,20,30,0.5)"),
        Some(Color::rgba(10, 20, 30, 0.5))
    );
    assert_eq!(
        Color::parse("rgba(100%, 0%, 0%, 50%)"),
        Some(Color::rgba(255, 0, 0, 0.5))
    );
    assert_eq!(Color::parse("red"), Some(Color::rgb(255, 0, 0)));
    assert_eq!(Color::parse("transparent"), Some(Color::TRANSPARENT));
    assert_eq!(Color::parse("rebeccapurple"), None); // not in the small set
    assert_eq!(Color::parse("hsl(0, 100%, 50%)"), None);
}

#[test]
fn color_format_and_lerp() {
    assert_eq!(Color::rgb(255, 128, 0).to_hex(), "#ff8000");
    assert_eq!(Color::rgba(255, 0, 0, 0.5).to_hex(), "#ff000080");
    assert_eq!(Color::rgb(1, 2, 3).to_css(), "rgb(1, 2, 3)");
    assert_eq!(Color::rgba(1, 2, 3, 0.25).to_css(), "rgba(1, 2, 3, 0.25)");

    let mid = Color::rgb(0, 0, 0).lerp(&Color::rgb(255, 255, 255), 0.5);
    assert_eq!(mid, Color::rgb(128, 128, 128));
    // Overshoot saturates instead of wrapping.
    let over = Color::rgb(200, 0, 0).lerp(&Color::rgb(255, 0, 0), 2.0);
    assert_eq!(over.r, 255);
    let alpha = Color::TRANSPARENT.lerp(&Color::BLACK, 0.5);
    close(alpha.a, 0.5);
}

#[test]
fn reduced_motion_helpers() {
    assert_eq!(MotionPreference::default(), MotionPreference::Full);
    assert!(MotionPreference::from_reduced_flag(true).is_reduced());
    close(collapse_duration(300.0, MotionPreference::Full), 300.0);
    close(collapse_duration(300.0, MotionPreference::Reduced), 0.0);

    let css = reduced_motion_css("*");
    assert!(css.starts_with("@media (prefers-reduced-motion: reduce)"));
    assert!(css.contains("animation-duration: 0.01ms !important;"));
    assert!(css.contains("transition-duration: 0.01ms !important;"));
}
