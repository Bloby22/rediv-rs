# rediv-state

Reactive state for [Rediv](../../README.md), in pure Rust — no external
dependencies in the core.

Rediv's runtime has local hook state (`use_state`), a plain shared
`Signal`/`Store` with no notifications, and a one-shot `Memo`. This crate
adds the reactive layer for state that lives outside a single component:
global/app state, shared stores, undo history, persisted settings.

- **`Atom<T>`** — a cloneable handle to one value: `get` / `set` /
  `update`, subscribers with an unsubscribe handle (`Subscription`,
  dropped = unsubscribed, `detach()` = forever), equality suppression
  (`set_if_changed` / `update_if_changed`), and batched notifications.
- **`batch`** — a thread-local transaction: writes inside apply
  immediately, subscribers are notified once at the end with the final
  value. One batch can span several atoms/stores. `Atom::batch` /
  `Store::batch` (alias `transaction`) are the same thing.
- **`Derived<T>`** — read-only value computed from one atom
  (`Derived::map`, `atom.map(..)`) or two (`Derived::combine`,
  `atom.combine(..)`), chainable (`derived.map_to(..)`). Recomputes only
  when a source actually changed (`PartialEq`), notifies only when the
  result changed.
- **`Store<S, A>`** — reducer/dispatch store: `dispatch(action)`,
  plain subscribers, `subscribe_with_action`, selector subscriptions
  (`select` / `select_immediate`, notified only when the selected slice
  changes), `dispatch_if_changed`, and middleware
  (`add_middleware`, runs before the reducer, returning `false` vetoes
  the dispatch; the handle removes it).
- **Persistence** — a string `Storage` trait plus `MemoryStorage`, and
  `save_atom` / `load_atom` / `persist_atom` (same for stores) using
  your own serialize/deserialize closures. No format is imposed; bring
  serde in your app if you want JSON.
- **`History<T>`** — undo/redo wrapper: `set` / `update`, `undo` /
  `redo`, `can_undo` / `can_redo`, bounded past stack
  (`History::with_limit`, default 100), subscribers like an atom.

```rust
use rediv_state::{batch, Atom, Derived};

let first = Atom::new("Ada".to_string());
let last = Atom::new("Lovelace".to_string());
let full = Derived::combine(&first, &last, |first, last| format!("{first} {last}"));
let _sub = full.subscribe(|name| println!("name: {name}"));

batch(|| {
    first.set("Grace".to_string());
    last.set("Hopper".to_string());
}); // one recompute, one notification: "Grace Hopper"
```

## Rediv integration (wasm32)

With the default `rediv` feature, on wasm32 the bridge mirrors atoms
into a component's hook `State` so changes re-render the component:

```rust,ignore
use rediv_state::{use_atom, Atom};
use std::cell::RefCell;

thread_local! {
    // Atoms are single-threaded, so globals live in a thread_local.
    static COUNT: RefCell<Atom<i32>> = RefCell::new(Atom::new(0));
}

fn counter() -> Node {
    let atom = COUNT.with(|count| count.borrow().clone());
    let count = use_atom(&atom); // read in render, write the atom
    el("button")
        .text(count.get().to_string())
        .on_click(move |_| atom.update(|value| *value += 1))
}
```

`use_atom` / `use_derived` keep the binding handle in a hook slot (they
consume two hook slots and must be called unconditionally, in the same
order, every render). `bind_atom_to_state` / `bind_derived_to_state` /
`bind_selector_to_state` are the explicit forms returning a
`Subscription` you keep alive yourself.

Persistence to the browser: `LocalStorage` / `SessionStorage` implement
`Storage` through the Rediv runtime, and
`persist_atom_to_local_storage` / `persist_store_to_local_storage`
restore-then-keep-saving in one call.

Disable default features (`default-features = false`) for the pure core
with no Rediv dependency; the core works on every target, native
included.

## Example

```sh
cargo run -p rediv-state --example counter_store
```

atoms, a derived value, persistence, a selector store and undo history
in one native program. (This needs the crate in the workspace members;
until then, copy the crate out or add it to the root `Cargo.toml`.)

## Honest limits

- **Single-threaded.** Handles are `Rc`-based like the Rediv runtime:
  neither `Send` nor `Sync`. Values must be `'static` and should be
  `Clone` — notification
  rounds hand subscribers a snapshot so callbacks may read/write safely.
  Wrap large values in an `Rc`.
- **The bridge is one-way.** Writing the atom re-renders the bound
  component; writing the hook `State` directly does not flow back into
  the atom (Rediv's `State` has no subscription API). Write the atom,
  read the state.
- **`use_atom` binds the first atom it sees.** Passing a different atom
  on a later render does not rebind, and calling it outside a component
  render drops the binding immediately (no hook slot to keep it in) —
  use `bind_atom_to_state` there.
- **Middleware is synchronous veto only.** No async actions/thunks, no
  action transformation. Do async work outside and dispatch the result.
- **Derived is eager and only for one/two sources** (chain `map` for
  more). Without `batch`, changing both `combine` sources recomputes
  twice. There is no lazy/pull-based evaluation or dependency tracking
  beyond the explicit sources.
- **Persistence is string-based and format-agnostic.** The runtime
  storage API has no remove operation, so `LocalStorage::remove` /
  `SessionStorage::remove` return an error.
- A subscriber that always writes its own atom will loop forever (each
  write queues one more notification round instead of recursing, so it
  will not overflow the stack — it just never settles). Guard with
  `set_if_changed`.

## License

MIT OR Apache-2.0, like the rest of Rediv.
