//! Atoms, a derived value, a reducer store, persistence and undo
//! history in one small native program.
//!
//! Run with `cargo run -p rediv-state --example counter_store`
//! (once the crate is a workspace member).

use rediv_state::{Atom, Derived, History, MemoryStorage, Store, batch, load_atom, persist_atom};

#[derive(Clone, PartialEq, Debug)]
struct Todos {
    items: Vec<String>,
    filter: String,
}

enum Action {
    Add(String),
    SetFilter(String),
}

fn main() {
    // Atom + derived.
    let count = Atom::new(0);
    let doubled = Derived::map(&count, |value| value * 2);
    let _doubled_sub = doubled.subscribe(|value| println!("doubled = {value}"));
    batch(|| {
        count.set(1);
        count.set(2);
        count.set(3);
    });
    println!("count = {}, doubled = {}", count.get(), doubled.get());

    // Persistence through MemoryStorage (localStorage on wasm32).
    let storage = MemoryStorage::new();
    let _persist = persist_atom(&count, storage.clone(), "count", |value| {
        Ok(value.to_string())
    });
    count.set(4);
    let restored = Atom::new(0);
    let loaded = load_atom(&restored, &storage, "count", |raw| {
        raw.parse::<i32>().map_err(|error| error.to_string())
    })
    .expect("load count");
    println!(
        "persisted count restored: {loaded}, value = {}",
        restored.get()
    );

    // Reducer store with a selector subscription: only fires when the
    // number of items changes, not when the filter changes.
    let store = Store::new(
        Todos {
            items: Vec::new(),
            filter: "all".to_string(),
        },
        |state: &mut Todos, action: &Action| match action {
            Action::Add(item) => state.items.push(item.clone()),
            Action::SetFilter(filter) => state.filter = filter.clone(),
        },
    );
    let _selector_sub = store.select(
        |state: &Todos| state.items.len(),
        |len| println!("todo count = {len}"),
    );
    store.dispatch(Action::Add("write tests".to_string()));
    store.dispatch(Action::SetFilter("open".to_string())); // selector stays quiet
    store.dispatch(Action::Add("ship it".to_string()));
    println!("final state: {:?}", store.get_state());

    // Undo/redo history.
    let history = History::with_limit("draft 1".to_string(), 10);
    history.set("draft 2".to_string());
    history.set("draft 3".to_string());
    history.undo();
    println!("after undo: {}", history.present());
    history.redo();
    println!("after redo: {}", history.present());
}
