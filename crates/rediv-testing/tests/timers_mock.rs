use std::cell::{Cell, RefCell};
use std::rc::Rc;

use rediv_testing::{Event, FakeTimers, MockFn, TimerError, el, render_tree, spy};

#[test]
fn timeouts_fire_in_due_order() {
    let timers = FakeTimers::new();
    let log = Rc::new(RefCell::new(Vec::new()));
    for (delay, name) in [(300, "c"), (100, "a"), (200, "b"), (100, "a2")] {
        let log = log.clone();
        timers.set_timeout(delay, move || log.borrow_mut().push(name));
    }
    assert_eq!(timers.pending_count(), 4);
    assert_eq!(timers.next_due_in(), Some(100));

    assert_eq!(timers.advance(150), 2);
    assert_eq!(*log.borrow(), vec!["a", "a2"]);
    assert_eq!(timers.now(), 150);

    assert_eq!(timers.advance(200), 2);
    assert_eq!(*log.borrow(), vec!["a", "a2", "b", "c"]);
    assert_eq!(timers.pending_count(), 0);
}

#[test]
fn clear_timeout_prevents_firing() {
    let timers = FakeTimers::new();
    let fired = Rc::new(Cell::new(false));
    let in_timer = fired.clone();
    let id = timers.set_timeout(100, move || in_timer.set(true));
    assert!(timers.clear_timeout(id));
    assert!(!timers.clear_timeout(id));
    timers.advance(1_000);
    assert!(!fired.get());
}

#[test]
fn interval_fires_repeatedly_without_drift() {
    let timers = FakeTimers::new();
    let ticks = Rc::new(RefCell::new(Vec::new()));
    let in_timer = ticks.clone();
    let clock = timers.clone();
    timers.set_interval(100, move || in_timer.borrow_mut().push(clock.now()));
    timers.advance(350);
    assert_eq!(*ticks.borrow(), vec![100, 200, 300]);
    timers.advance(100);
    assert_eq!(*ticks.borrow(), vec![100, 200, 300, 400]);
}

#[test]
fn callback_can_schedule_and_clear_itself() {
    let timers = FakeTimers::new();
    let count = Rc::new(Cell::new(0));

    // Interval that stops itself after three ticks.
    let id_slot = Rc::new(Cell::new(None));
    let in_timer = count.clone();
    let timers_in = timers.clone();
    let slot_in = id_slot.clone();
    let id = timers.set_interval(50, move || {
        in_timer.set(in_timer.get() + 1);
        if in_timer.get() == 3 {
            timers_in.clear_interval(slot_in.get().expect("id set"));
        }
    });
    id_slot.set(Some(id));

    // Timeout that schedules another timeout inside the advance window.
    let chained = Rc::new(Cell::new(false));
    let chained_in = chained.clone();
    let timers_chain = timers.clone();
    timers.set_timeout(10, move || {
        let chained = chained_in.clone();
        timers_chain.set_timeout(10, move || chained.set(true));
    });

    timers.advance(1_000);
    assert_eq!(count.get(), 3);
    assert!(chained.get());
    assert_eq!(timers.pending_count(), 0);
}

#[test]
fn run_pending_and_advance_to_next() {
    let timers = FakeTimers::new();
    let log = Rc::new(RefCell::new(Vec::new()));
    let in_timer = log.clone();
    timers.set_timeout(0, move || in_timer.borrow_mut().push("now"));
    let in_timer = log.clone();
    timers.set_timeout(500, move || in_timer.borrow_mut().push("later"));

    assert_eq!(timers.run_pending(), 1);
    assert_eq!(timers.now(), 0);
    assert!(timers.advance_to_next());
    assert_eq!(timers.now(), 500);
    assert_eq!(*log.borrow(), vec!["now", "later"]);
    assert!(!timers.advance_to_next());
}

#[test]
fn run_all_drains_timeouts_but_guards_intervals() {
    let timers = FakeTimers::new();
    let count = Rc::new(Cell::new(0));
    for delay in [10, 20, 30] {
        let count = count.clone();
        timers.set_timeout(delay, move || count.set(count.get() + 1));
    }
    assert_eq!(timers.run_all(), 3);
    assert_eq!(timers.now(), 30);

    let timers = FakeTimers::new().with_loop_guard(25);
    timers.set_interval(1, || {});
    assert_eq!(
        timers.try_run_all(),
        Err(TimerError::LoopGuard {
            fired: 25,
            limit: 25
        })
    );
}

#[test]
fn mock_records_calls_and_stubs_returns() {
    let save = MockFn::stub(42);
    assert_eq!(save.call("draft".to_string()), 42);
    assert_eq!(save.call("final".to_string()), 42);
    assert_eq!(save.call_count(), 2);
    assert!(save.called_with(&"final".to_string()));
    assert_eq!(save.last_call(), Some("final".to_string()));
    save.assert_called_times(2);
    save.assert_called_with(&"draft".to_string());

    save.reset();
    assert!(!save.was_called());
    save.assert_not_called();
}

#[test]
fn mock_sequence_repeats_last_value() {
    let next = MockFn::sequence(vec![1, 2, 3]);
    assert_eq!(next.call(()), 1);
    assert_eq!(next.call0(), 2);
    assert_eq!(next.call0(), 3);
    assert_eq!(next.call0(), 3);
}

#[test]
fn mock_wraps_real_implementation() {
    let double = MockFn::new(|value: i32| value * 2);
    assert_eq!(double.call(21), 42);
    double.assert_called_with(&21);
}

#[test]
fn spy_as_event_handler_and_recorder() {
    let clicks = spy::<String>();
    let inputs = MockFn::<Event, ()>::stub(());
    let mut screen = render_tree(
        el("div")
            .child(
                el("button")
                    .on_click(clicks.as_event_handler())
                    .child("Go")
                    .build(),
            )
            .child(
                el("input")
                    .aria_label("Name")
                    .on("input", inputs.as_event_recorder())
                    .build(),
            )
            .build(),
    );
    let button = screen.get_by_role("button");
    screen.click(&button);
    clicks.assert_called_times(1);
    assert!(clicks.called_with(&"click".to_string()));

    let input = screen.get_by_role("textbox");
    screen.type_text(&input, "ab");
    let values: Vec<Option<String>> = inputs
        .calls()
        .into_iter()
        .map(|event| event.value)
        .collect();
    assert_eq!(values, vec![Some("a".to_string()), Some("ab".to_string())]);
}

#[test]
#[should_panic(expected = "expected mock to be called 2 time(s)")]
fn mock_assert_called_times_panics_with_calls() {
    let mock = spy::<i32>();
    mock.call(1);
    mock.assert_called_times(2);
}
