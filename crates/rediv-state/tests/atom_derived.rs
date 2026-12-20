use std::cell::{Cell, RefCell};
use std::rc::Rc;

use rediv_state::{Atom, Derived, batch};

fn recorder<T: Clone + 'static>() -> (Rc<RefCell<Vec<T>>>, impl FnMut(&T) + 'static) {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let in_sub = seen.clone();
    (seen, move |value: &T| {
        in_sub.borrow_mut().push(value.clone())
    })
}

#[test]
fn atom_get_set_update_and_clones_share() {
    let atom = Atom::new(1);
    let clone = atom.clone();
    assert!(atom.same_atom(&clone));
    clone.set(2);
    assert_eq!(atom.get(), 2);
    atom.update(|value| *value += 10);
    assert_eq!(clone.get(), 12);
    assert_eq!(atom.with(|value| *value * 2), 24);
    assert_eq!(atom.replace(0), 12);
    assert_eq!(atom.get(), 0);
}

#[test]
fn subscribers_are_notified_and_unsubscribe_on_drop() {
    let atom = Atom::new(0);
    let (seen, record) = recorder::<i32>();
    let subscription = atom.subscribe(record);
    assert!(subscription.is_active());
    assert_eq!(atom.subscriber_count(), 1);

    atom.set(1);
    atom.set(1); // plain set always notifies
    assert_eq!(*seen.borrow(), vec![1, 1]);

    drop(subscription);
    assert_eq!(atom.subscriber_count(), 0);
    atom.set(2);
    assert_eq!(*seen.borrow(), vec![1, 1]);
}

#[test]
fn explicit_unsubscribe_and_detach() {
    let atom = Atom::new(0);
    let (seen_a, record_a) = recorder::<i32>();
    let (seen_b, record_b) = recorder::<i32>();
    let sub_a = atom.subscribe(record_a);
    atom.subscribe(record_b).detach();

    sub_a.unsubscribe();
    atom.set(5);
    assert!(seen_a.borrow().is_empty());
    assert_eq!(*seen_b.borrow(), vec![5]);
    // Detached subscription cannot be removed.
    assert_eq!(atom.subscriber_count(), 1);
}

#[test]
fn subscribe_immediate_calls_with_current_value_first() {
    let atom = Atom::new(7);
    let (seen, record) = recorder::<i32>();
    let _sub = atom.subscribe_immediate(record);
    assert_eq!(*seen.borrow(), vec![7]);
    atom.set(8);
    assert_eq!(*seen.borrow(), vec![7, 8]);
}

#[test]
fn equality_suppression() {
    let atom = Atom::new(1);
    let (seen, record) = recorder::<i32>();
    let _sub = atom.subscribe(record);

    assert!(!atom.set_if_changed(1));
    assert!(atom.set_if_changed(2));
    assert!(!atom.update_if_changed(|value| *value = 2));
    assert!(atom.update_if_changed(|value| *value += 1));
    assert_eq!(atom.get(), 3);
    assert_eq!(*seen.borrow(), vec![2, 3]);
}

#[test]
fn batch_coalesces_notifications_across_atoms() {
    let a = Atom::new(0);
    let b = Atom::new(0);
    let (seen_a, record_a) = recorder::<i32>();
    let (seen_b, record_b) = recorder::<i32>();
    let _sub_a = a.subscribe(record_a);
    let _sub_b = b.subscribe(record_b);

    let result = batch(|| {
        a.set(1);
        a.set(2);
        b.set(9);
        // Values update immediately, notifications are deferred.
        assert_eq!(a.get(), 2);
        assert!(seen_a.borrow().is_empty());
        batch(|| a.set(3)); // nested batch does not flush early
        assert!(seen_a.borrow().is_empty());
        "done"
    });

    assert_eq!(result, "done");
    assert_eq!(*seen_a.borrow(), vec![3]);
    assert_eq!(*seen_b.borrow(), vec![9]);
}

#[test]
fn atom_batch_and_transaction_aliases() {
    let atom = Atom::new(0);
    let calls = Rc::new(Cell::new(0));
    let in_sub = calls.clone();
    let _sub = atom.subscribe(move |_| in_sub.set(in_sub.get() + 1));

    atom.batch(|| {
        atom.set(1);
        atom.set(2);
    });
    atom.transaction(|| {
        atom.set(3);
        atom.set(4);
    });
    assert_eq!(calls.get(), 2);
    assert_eq!(atom.get(), 4);
}

#[test]
fn batch_with_only_suppressed_changes_notifies_nobody() {
    let atom = Atom::new(1);
    let calls = Rc::new(Cell::new(0));
    let in_sub = calls.clone();
    let _sub = atom.subscribe(move |_| in_sub.set(in_sub.get() + 1));

    batch(|| {
        assert!(!atom.set_if_changed(1));
    });
    assert_eq!(calls.get(), 0);
}

#[test]
fn subscriber_can_write_atom_without_recursing() {
    let atom = Atom::new(0);
    let (seen, record) = recorder::<i32>();
    let _record_sub = atom.subscribe(record);
    let writer = atom.clone();
    let _writer_sub = atom.subscribe(move |value| {
        if *value < 3 {
            writer.set(value + 1);
        }
    });

    atom.set(1);
    assert_eq!(atom.get(), 3);
    assert_eq!(*seen.borrow(), vec![1, 2, 3]);
}

#[test]
fn unsubscribing_during_notification_skips_pending_subscriber() {
    let atom = Atom::new(0);
    let (seen, record) = recorder::<i32>();
    let victim = Rc::new(RefCell::new(Some(atom.subscribe(record))));
    let victim_in_sub = victim.clone();
    let _killer = atom.subscribe(move |_| {
        // First subscriber registered runs first, so register order
        // matters: this one runs after the victim in round one...
        drop(victim_in_sub.borrow_mut().take());
    });

    atom.set(1);
    atom.set(2);
    // Victim saw the first value, then was unsubscribed before the second.
    assert_eq!(*seen.borrow(), vec![1]);
}

#[test]
fn derived_map_recomputes_only_on_real_change() {
    let source = Atom::new(2);
    let computes = Rc::new(Cell::new(0));
    let in_map = computes.clone();
    let doubled = Derived::map(&source, move |value| {
        in_map.set(in_map.get() + 1);
        value * 2
    });
    assert_eq!(doubled.get(), 4);
    assert_eq!(computes.get(), 1);

    source.set(2); // equal value: no recompute
    assert_eq!(computes.get(), 1);

    let (seen, record) = recorder::<i32>();
    let _sub = doubled.subscribe(record);
    source.set(3);
    assert_eq!(doubled.get(), 6);
    assert_eq!(computes.get(), 2);
    assert_eq!(*seen.borrow(), vec![6]);
}

#[test]
fn derived_suppresses_equal_results() {
    let source = Atom::new(1);
    // Parity: 1 -> 3 keeps the same derived value.
    let is_odd = Derived::map(&source, |value| value % 2 == 1);
    let (seen, record) = recorder::<bool>();
    let _sub = is_odd.subscribe(record);

    source.set(3);
    assert!(seen.borrow().is_empty());
    source.set(4);
    assert_eq!(*seen.borrow(), vec![false]);
}

#[test]
fn derived_combine_and_batch() {
    let first = Atom::new("Ada".to_string());
    let last = Atom::new("Lovelace".to_string());
    let computes = Rc::new(Cell::new(0));
    let in_combine = computes.clone();
    let full = Derived::combine(&first, &last, move |first, last| {
        in_combine.set(in_combine.get() + 1);
        format!("{first} {last}")
    });
    assert_eq!(full.get(), "Ada Lovelace");

    let (seen, record) = recorder::<String>();
    let _sub = full.subscribe(record);

    // Without a batch each source change recomputes.
    first.set("Grace".to_string());
    assert_eq!(full.get(), "Grace Lovelace");

    // With a batch: one recompute, one notification, both new values.
    let before = computes.get();
    batch(|| {
        first.set("Edsger".to_string());
        last.set("Dijkstra".to_string());
    });
    assert_eq!(computes.get(), before + 1);
    assert_eq!(full.get(), "Edsger Dijkstra");
    assert_eq!(
        *seen.borrow(),
        vec!["Grace Lovelace".to_string(), "Edsger Dijkstra".to_string()]
    );
}

#[test]
fn derived_chains_and_keeps_sources_alive() {
    let source = Atom::new(1);
    let plus_one = source.map(|value| value + 1);
    let times_ten = plus_one.map_to(|value| value * 10);
    drop(plus_one); // intermediate kept alive by times_ten
    assert_eq!(times_ten.get(), 20);
    source.set(2);
    assert_eq!(times_ten.get(), 30);

    let combined = source.combine(&Atom::new(100), |a, b| a + b);
    assert_eq!(combined.get(), 102);
}

#[test]
fn dropping_derived_unsubscribes_from_source() {
    let source = Atom::new(1);
    let doubled = Derived::map(&source, |value| value * 2);
    let clone = doubled.clone();
    assert_eq!(source.subscriber_count(), 1);
    drop(doubled);
    assert_eq!(source.subscriber_count(), 1); // clone keeps it alive
    drop(clone);
    assert_eq!(source.subscriber_count(), 0);
}
