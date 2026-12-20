//! Easing, tweens, keyframes, springs, stagger, FLIP and a player —
//! all sampled with injected time in one native program.
//!
//! Run with `cargo run -p rediv-animation --example animation_demo`.

use rediv_animation::{
    AnimationCss, Color, CssKeyframes, Easing, Keyframes, MotionPreference, Player, Rect, Spring,
    StaggerFrom, Timeline, Transform, Transition, Tween, flip_invert, reduced_motion_css,
    transitions_css,
};

fn main() {
    // A tween sampled at injected times (a frame loop would supply
    // real elapsed milliseconds).
    let fade = Tween::new(0.0, 1.0, 300.0).easing(Easing::CubicOut);
    for elapsed in [0.0, 75.0, 150.0, 300.0] {
        let sample = fade.sample(elapsed);
        println!(
            "fade at {elapsed:>5.0}ms: opacity {:.3} ({:?})",
            sample.value, sample.phase
        );
    }

    // Colors and transforms interpolate too.
    let tint = Tween::new(
        Color::parse("#2563eb").unwrap(),
        Color::parse("#dc2626").unwrap(),
        400.0,
    )
    .easing(Easing::SineInOut);
    println!("tint midway: {}", tint.value_at(200.0).to_hex());

    let slide = Tween::new(
        Transform::translate(0.0, 16.0),
        Transform::identity(),
        250.0,
    )
    .easing(Easing::BackOut);
    println!("slide midway: {}", slide.value_at(125.0).to_css());

    // Keyframes: sampled in Rust, or emitted as CSS for the browser.
    let pulse = Keyframes::new("pulse")
        .stop(0.0, 1.0)
        .stop_eased(0.5, 1.1, Easing::SineInOut)
        .stop(1.0, 1.0);
    println!("pulse scale at 25%: {:.3}", pulse.sample(0.25));
    println!("{}", pulse.to_css("scale", |value| value.to_string()));
    println!(
        "animation: {};",
        AnimationCss::new("pulse", 600.0)
            .easing(Easing::SineInOut)
            .to_css()
    );

    let card = CssKeyframes::new("card-in")
        .stop_eased(
            0.0,
            [("opacity", "0"), ("transform", "translateY(8px)")],
            Easing::EASE_OUT,
        )
        .stop(1.0, [("opacity", "1"), ("transform", "none")]);
    println!("{}", card.to_css());
    println!(
        "transition: {};",
        transitions_css(&[
            Transition::new("opacity", 200.0).easing(Easing::EASE_OUT),
            Transition::new("transform", 300.0).easing(Easing::CubicOut),
        ])
    );

    // A spring chasing a target at 60fps until it settles.
    let mut spring = Spring::WOBBLY.value(0.0);
    spring.set_target(100.0);
    let mut frames = 0;
    while !spring.step(1000.0 / 60.0) {
        frames += 1;
    }
    println!(
        "wobbly spring settled at {:.1} after {frames} frames",
        spring.value()
    );

    // Staggered list entrance.
    let list = Timeline::stagger(4, 60.0, StaggerFrom::Start, |_| {
        Tween::new(0.0, 1.0, 240.0).easing(Easing::Linear)
    });
    println!(
        "stagger opacities at 180ms: {:?} (total {:?}ms)",
        list.values_at(180.0),
        list.total_duration_ms()
    );

    // FLIP: element moved/grew; invert, then animate to identity.
    let first = Rect::new(16.0, 16.0, 120.0, 80.0);
    let last = Rect::new(16.0, 200.0, 240.0, 80.0);
    let invert = flip_invert(first, last);
    let flip = Tween::new(invert, Transform::identity(), 300.0).easing(Easing::CubicInOut);
    println!("flip invert: {}", invert.to_css());
    println!("flip midway: {}", flip.value_at(150.0).to_css());

    // Player with a fake clock: play, pause, resume, finish.
    let mut player = Player::for_tween(&fade);
    player.play(1_000.0);
    player.pause(1_100.0);
    println!("paused at {:.0}ms", player.position_at(5_000.0));
    player.play(5_000.0);
    let tick = player.tick(5_250.0);
    println!(
        "player tick: {:.0}ms, {:?}, just_finished={}",
        tick.position_ms, tick.state, tick.just_finished
    );

    // Reduced motion: same end state, no movement.
    let reduced = fade.clone().respecting(MotionPreference::Reduced);
    println!(
        "reduced-motion fade at 0ms: {} ({:?})",
        reduced.value_at(0.0),
        reduced.sample(0.0).phase
    );
    println!("{}", reduced_motion_css(".animated"));
}
