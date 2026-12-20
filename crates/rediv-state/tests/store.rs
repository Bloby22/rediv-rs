use std::cell::{Cell, RefCell};
use std::rc::Rc;

use rediv_state::{Store, batch};

#[derive(Clone, PartialEq, Debug)]
struct State {
    count: i32,
    name: String,
}

#[derive(Clone, PartialEq, Debug)]
enum Action {
    Increment,
    Add(i32),
    Rename(String),
    Noop,
}

fn counter_store() -> Store<State, Action> {
    Store::new(
        State {
            count: 0,
            name: "a".to_string(),
        },
        |state, action| match action {
            Action::Increment => state.count += 1,
            Action::Add(by) => state.count += by,
            Action::Rename(name) => state.name = name.clone(),
            Action::Noop => {}
        },
    )
}

#[test]
fn dispatch_reducer_and_subscribers() {
    let store = counter_store();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let in_sub = seen.clone();
    let _sub = store.subscribe(move |state| in_sub.borrow_mut().push(state.count));

    assert!(store.dispatch(Action::Increment));
    assert!(store.dispatch(Action::Add(10)));
    assert_eq!(store.get_state().count, 11);
    assert_eq!(store.with_state(|state| state.name.clone()), "a");
    assert_eq!(*seen.borrow(), vec![1, 11]);

    // Clone shares state.
    let clone = store.clone();
    clone.dispatch(Action::Increment);
    assert_eq!(store.get_state().count, 12);
}

#[test]
fn subscribe_with_action_and_set_state() {
    let store = counter_store();
    let actions = Rc::new(RefCell::new(Vec::new()));
    let in_sub = actions.clone();
    let _action_sub =
        store.subscribe_with_action(move |_, action| in_sub.borrow_mut().push(action.clone()));
    let plain_calls = Rc::new(Cell::new(0));
    let in_plain = plain_calls.clone();
    let _plain_sub = store.subscribe(move |_| in_plain.set(in_plain.get() + 1));

    store.dispatch(Action::Increment);
    store.set_state(State {
        count: 99,
        name: "loaded".to_string(),
    });

    // set_state has no action: action subscribers skip it, plain ones fire.
    assert_eq!(*actions.borrow(), vec![Action::Increment]);
    assert_eq!(plain_calls.get(), 2);
    assert_eq!(store.get_state().count, 99);
}

#[test]
fn selector_notifies_only_when_selected_changes() {
    let store = counter_store();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let in_sub = seen.clone();
    let _sub = store.select(
        |state: &State| state.count,
        move |count| in_sub.borrow_mut().push(*count),
    );

    store.dispatch(Action::Rename("b".to_string())); // count unchanged
    store.dispatch(Action::Noop);
    assert!(seen.borrow().is_empty());

    store.dispatch(Action::Increment);
    store.dispatch(Action::Rename("c".to_string()));
    store.dispatch(Action::Add(5));
    assert_eq!(*seen.borrow(), vec![1, 6]);
}

#[test]
fn select_immediate_fires_with_current_selection() {
    let store = counter_store();
    store.dispatch(Action::Add(3));
    let seen = Rc::new(RefCell::new(Vec::new()));
    let in_sub = seen.clone();
    let _sub = store.select_immediate(
        |state: &State| state.name.clone(),
        move |name| in_sub.borrow_mut().push(name.clone()),
    );
    assert_eq!(*seen.borrow(), vec!["a".to_string()]);
    store.dispatch(Action::Rename("z".to_string()));
    assert_eq!(*seen.borrow(), vec!["a".to_string(), "z".to_string()]);
}

#[test]
fn middleware_can_veto_and_be_removed() {
    let store = counter_store();
    let seen_actions = Rc::new(RefCell::new(Vec::new()));
    let in_middleware = seen_actions.clone();
    // Veto negative adds; record everything middleware sees.
    let guard = store.add_middleware(move |_state, action| {
        in_middleware.borrow_mut().push(action.clone());
        !matches!(action, Action::Add(by) if *by < 0)
    });
    assert_eq!(store.middleware_count(), 1);

    let notifications = Rc::new(Cell::new(0));
    let in_sub = notifications.clone();
    let _sub = store.subscribe(move |_| in_sub.set(in_sub.get() + 1));

    assert!(store.dispatch(Action::Add(5)));
    assert!(!store.dispatch(Action::Add(-1))); // vetoed
    assert_eq!(store.get_state().count, 5);
    assert_eq!(notifications.get(), 1);
    assert_eq!(
        *seen_actions.borrow(),
        vec![Action::Add(5), Action::Add(-1)]
    );

    drop(guard);
    assert_eq!(store.middleware_count(), 0);
    assert!(store.dispatch(Action::Add(-2)));
    assert_eq!(store.get_state().count, 3);
}

#[test]
fn middleware_sees_state_before_action() {
    let store = counter_store();
    let counts_seen = Rc::new(RefCell::new(Vec::new()));
    let in_middleware = counts_seen.clone();
    let _guard = store.add_middleware(move |state, _action| {
        in_middleware.borrow_mut().push(state.count);
        true
    });
    store.dispatch(Action::Add(10));
    store.dispatch(Action::Add(10));
    assert_eq!(*counts_seen.borrow(), vec![0, 10]);
}

#[test]
fn dispatch_if_changed_suppresses_noop() {
    let store = counter_store();
    let notifications = Rc::new(Cell::new(0));
    let in_sub = notifications.clone();
    let _sub = store.subscribe(move |_| in_sub.set(in_sub.get() + 1));

    assert!(!store.dispatch_if_changed(Action::Noop));
    assert!(!store.dispatch_if_changed(Action::Rename("a".to_string())));
    assert!(store.dispatch_if_changed(Action::Increment));
    assert_eq!(notifications.get(), 1);

    assert!(!store.set_state_if_changed(store.get_state()));
    assert!(store.set_state_if_changed(State {
        count: 50,
        name: "a".to_string(),
    }));
    assert_eq!(notifications.get(), 2);
}

#[test]
fn batched_dispatches_notify_once_with_last_action() {
    let store = counter_store();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let in_sub = seen.clone();
    let _sub = store.subscribe_with_action(move |state, action| {
        in_sub.borrow_mut().push((state.count, action.clone()))
    });
    let selected = Rc::new(RefCell::new(Vec::new()));
    let in_select = selected.clone();
    let _select_sub = store.select(
        |state: &State| state.count,
        move |count| in_select.borrow_mut().push(*count),
    );

    batch(|| {
        store.dispatch(Action::Increment);
        store.dispatch(Action::Increment);
        store.dispatch(Action::Add(10));
        assert_eq!(store.get_state().count, 12); // state is current
        assert!(seen.borrow().is_empty()); // notifications deferred
    });

    assert_eq!(*seen.borrow(), vec![(12, Action::Add(10))]);
    assert_eq!(*selected.borrow(), vec![12]);
}

#[test]
fn store_batch_alias_and_unsubscribe() {
    let store = counter_store();
    let notifications = Rc::new(Cell::new(0));
    let in_sub = notifications.clone();
    let subscription = store.subscribe(move |_| in_sub.set(in_sub.get() + 1));

    store.batch(|| {
        store.dispatch(Action::Increment);
        store.dispatch(Action::Increment);
    });
    assert_eq!(notifications.get(), 1);

    drop(subscription);
    assert_eq!(store.subscriber_count(), 0);
    store.dispatch(Action::Increment);
    assert_eq!(notifications.get(), 1);
}

#[test]
fn subscriber_can_dispatch_without_recursing() {
    let store = counter_store();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let in_sub = seen.clone();
    let _record = store.subscribe(move |state| in_sub.borrow_mut().push(state.count));
    let dispatcher = store.clone();
    let _chain = store.subscribe(move |state| {
        if state.count < 3 {
            dispatcher.dispatch(Action::Increment);
        }
    });

    store.dispatch(Action::Increment);
    assert_eq!(store.get_state().count, 3);
    assert_eq!(*seen.borrow(), vec![1, 2, 3]);
}
