use rediv_animation::{
    Direction, Easing, LoopMode, Phase, PlaybackState, Player, Repeat, Spring, StaggerFrom,
    Timeline, Tween, stagger_offsets,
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
fn spring_settles_on_target() {
    let mut value = Spring::GENTLE.value(0.0);
    value.set_target(100.0);
    let mut settled = false;
    for _ in 0..600 {
        // 10 seconds of 60fps frames is far more than enough.
        if value.step(1000.0 / 60.0) {
            settled = true;
            break;
        }
    }
    assert!(settled);
    close(value.value(), 100.0);
    close(value.velocity(), 0.0);
    assert!(value.is_settled());
    // Stepping a settled spring stays settled.
    assert!(value.step(16.0));
}

#[test]
fn underdamped_spring_overshoots_stiff_settles_faster() {
    let wobbly = Spring::WOBBLY.simulate(0.0, 1.0, 1000.0 / 60.0, 600);
    assert!(wobbly.iter().any(|value| *value > 1.0), "wobbly overshoots");
    close(*wobbly.last().unwrap(), 1.0);

    let molasses = Spring::MOLASSES.simulate(0.0, 1.0, 1000.0 / 60.0, 3600);
    assert!(
        molasses.iter().all(|value| *value <= 1.0),
        "overdamped never overshoots"
    );
    close(*molasses.last().unwrap(), 1.0);
}

#[test]
fn spring_damping_ratio_and_presets() {
    assert!(Spring::WOBBLY.is_underdamped());
    assert!(!Spring::MOLASSES.is_underdamped());
    // Critically damped: c = 2*sqrt(k*m).
    let critical = Spring::new(100.0, 20.0, 1.0);
    close(critical.damping_ratio(), 1.0);
    // Non-positive mass is repaired instead of dividing by zero.
    assert_eq!(Spring::new(100.0, 10.0, 0.0).mass, 1.0);
}

#[test]
fn spring_retarget_keeps_velocity() {
    let mut value = Spring::STIFF.value(0.0);
    value.set_target(100.0);
    for _ in 0..10 {
        value.step(1000.0 / 60.0);
    }
    let velocity_before = value.velocity();
    assert!(velocity_before > 0.0);
    value.set_target(0.0);
    close(value.velocity(), velocity_before);
    // And it eventually settles back at 0.
    for _ in 0..600 {
        if value.step(1000.0 / 60.0) {
            break;
        }
    }
    close(value.value(), 0.0);
}

#[test]
fn spring_jump_and_velocity() {
    let mut value = Spring::default().value(0.0);
    value.jump_to(50.0);
    assert!(value.is_settled());
    close(value.value(), 50.0);

    value.set_velocity(200.0);
    assert!(!value.is_settled());
    value.step(16.0);
    assert!(value.value() > 50.0);

    // Zero/negative dt does not move an unsettled spring.
    let mut still = Spring::GENTLE.value(0.0);
    still.set_target(10.0);
    assert!(!still.step(0.0));
    close(still.value(), 0.0);
}

#[test]
fn spring_large_step_is_stable() {
    // One huge frame (tab hitch) must not explode a stiff spring.
    let mut value = Spring::STIFF.value(0.0);
    value.set_target(1.0);
    value.step(5000.0); // clamped to 1s of simulation, substepped
    assert!(value.value().is_finite());
    assert!(value.value().abs() < 2.0);
}

#[test]
fn timeline_parallel_and_sequence() {
    let parallel = Timeline::parallel(vec![linear(0.0, 1.0, 100.0), linear(0.0, 2.0, 200.0)]);
    assert_eq!(parallel.total_duration_ms(), Some(200.0));
    assert_eq!(parallel.values_at(100.0), vec![1.0, 1.0]);
    assert!(parallel.is_finished_at(200.0));
    assert!(!parallel.is_finished_at(150.0));

    let sequence = Timeline::sequence(vec![linear(0.0, 1.0, 100.0), linear(0.0, 1.0, 100.0)]);
    assert_eq!(sequence.total_duration_ms(), Some(200.0));
    let samples = sequence.sample(150.0);
    assert_eq!(samples[0].0, "0");
    assert_eq!(samples[0].1.phase, Phase::Finished);
    assert_eq!(samples[1].1.phase, Phase::Running);
    close(samples[1].1.value, 0.5);
    assert_eq!(sequence.phase_counts(50.0), (1, 1, 0));
}

#[test]
fn timeline_named_tracks_and_offsets() {
    let mut timeline = Timeline::new();
    timeline.push("fade", 0.0, linear(0.0, 1.0, 100.0));
    timeline.push("slide", 50.0, linear(0.0, 10.0, 100.0));
    assert_eq!(timeline.total_duration_ms(), Some(150.0));
    let samples = timeline.sample(25.0);
    assert_eq!(samples[1].0, "slide");
    assert_eq!(samples[1].1.phase, Phase::Pending);
    close(samples[1].1.value, 0.0);
}

#[test]
fn timeline_infinite_track() {
    let timeline = Timeline::parallel(vec![
        linear(0.0, 1.0, 100.0).repeat(Repeat::Infinite),
        linear(0.0, 1.0, 100.0),
    ]);
    assert_eq!(timeline.total_duration_ms(), None);
    assert!(!timeline.is_finished_at(1e9));

    // A track sequenced after an infinite one never starts.
    let sequence = Timeline::sequence(vec![
        linear(0.0, 1.0, 100.0).repeat(Repeat::Infinite),
        linear(0.0, 1.0, 100.0),
    ]);
    assert_eq!(sequence.sample(1e6)[1].1.phase, Phase::Pending);
}

#[test]
fn stagger_offsets_and_timeline() {
    assert_eq!(
        stagger_offsets(4, 50.0, StaggerFrom::Start),
        vec![0.0, 50.0, 100.0, 150.0]
    );
    assert_eq!(
        stagger_offsets(4, 50.0, StaggerFrom::End),
        vec![150.0, 100.0, 50.0, 0.0]
    );
    assert_eq!(
        stagger_offsets(5, 50.0, StaggerFrom::Center),
        vec![100.0, 50.0, 0.0, 50.0, 100.0]
    );

    let timeline = Timeline::stagger(3, 100.0, StaggerFrom::Start, |_| linear(0.0, 1.0, 100.0));
    assert_eq!(timeline.total_duration_ms(), Some(300.0));
    assert_eq!(timeline.values_at(150.0), vec![1.0, 0.5, 0.0]);
}

#[test]
fn player_play_pause_resume() {
    let mut player = Player::new(Some(1000.0));
    assert_eq!(player.state(), PlaybackState::Idle);
    close(player.position_at(500.0), 0.0);

    player.play(1000.0);
    assert!(player.is_playing());
    close(player.position_at(1250.0), 250.0);

    player.pause(1250.0);
    assert_eq!(player.state(), PlaybackState::Paused);
    close(player.position_at(9000.0), 250.0); // frozen

    player.play(2000.0);
    close(player.position_at(2300.0), 550.0);
}

#[test]
fn player_finishes_once_and_restarts() {
    let mut player = Player::new(Some(500.0));
    player.play(0.0);
    let tick = player.tick(250.0);
    close(tick.position_ms, 250.0);
    assert!(!tick.just_finished);

    let tick = player.tick(600.0);
    close(tick.position_ms, 500.0);
    assert_eq!(tick.state, PlaybackState::Finished);
    assert!(tick.just_finished);
    // just_finished fires exactly once.
    assert!(!player.tick(700.0).just_finished);

    // Play from finished restarts.
    player.play(1000.0);
    close(player.position_at(1100.0), 100.0);
}

#[test]
fn player_seek_and_rate() {
    let mut player = Player::new(Some(1000.0));
    player.seek(400.0, 0.0);
    assert_eq!(player.state(), PlaybackState::Paused);
    close(player.position_at(0.0), 400.0);
    // Seeks clamp to the duration.
    player.seek(5000.0, 0.0);
    close(player.position_at(0.0), 1000.0);
    player.seek(0.0, 0.0);

    player.play(0.0);
    player.set_rate(2.0, 100.0); // at position 100, now double speed
    close(player.position_at(200.0), 300.0);
    player.set_rate(-1.0, 200.0); // reverse from 300
    close(player.position_at(350.0), 150.0);
    // Reversing past the start finishes there.
    let tick = player.tick(1000.0);
    close(tick.position_ms, 0.0);
    assert_eq!(tick.state, PlaybackState::Finished);
    assert!(tick.just_finished);
}

#[test]
fn player_loop_wraps() {
    let mut player = Player::new(Some(400.0)).with_loop_mode(LoopMode::Loop);
    player.play(0.0);
    close(player.position_at(450.0), 50.0);
    close(player.position_at(800.0), 0.0);
    let tick = player.tick(10_000.0);
    assert_eq!(tick.state, PlaybackState::Playing);
    assert!(!tick.just_finished);
}

#[test]
fn player_infinite_and_for_tween() {
    let tween = linear(0.0, 1.0, 100.0)
        .delay(50.0)
        .repeat(Repeat::Count(2))
        .direction(Direction::Alternate);
    let player = Player::for_tween(&tween);
    assert_eq!(player.duration_ms(), Some(250.0));

    let mut infinite = Player::new(None);
    infinite.play(0.0);
    let tick = infinite.tick(1_000_000.0);
    assert_eq!(tick.state, PlaybackState::Playing);
    close(tick.position_ms, 1_000_000.0);
    infinite.stop();
    assert_eq!(infinite.state(), PlaybackState::Idle);
    close(infinite.position_at(1_000_000.0), 0.0);
}
