# rediv-testing

Testing utilities for [Rediv](../../README.md), in pure Rust — no
external dependencies in the core, and everything runs natively with
plain `cargo test`.

Rediv's runtime only exists on wasm32, so this crate mirrors its
virtual tree with a native type (`VNode`, same `el(tag).attr(..)
.class(..).child(..).on(..)` builder shape) and adds the testing
layer around it, in the Testing Library spirit: query by role and
accessible name, fire user events, assert with matchers, snapshot
the tree.

- **Render harness** — `render(component)` mounts a closure and
  re-renders after every user event; `render_tree(tree)` mounts a
  static tree and mutates it in place. `act(..)` wraps external
  state changes, `rerender()` forces a render, `debug()` prints the
  tree.
- **Queries** — `get_by_role` / `get_by_role_named` (implicit ARIA
  roles for common tags, explicit `role` wins; accessible name from
  `aria-label`, `aria-labelledby`, `alt`, associated `<label>`,
  placeholder, or text), `get_by_label_text`, `get_by_text`
  (exact by default, `contains(..)` / `exact_ignore_case(..)` for
  the rest), `get_by_placeholder`, `get_by_test_id`, and
  tag/class/id/attr variants. Every family has `query_by_*`
  (`Option`, panics on multiple) and `get_all_by_*`. Failures panic
  with the pretty-printed tree.
- **User events** — `click` (respects `disabled` and disabled
  fieldsets, toggles checkbox/radio, submits forms from submit
  buttons, forwards label clicks), `type_text` (per-character
  `keydown`/`keypress`/`input`/`keyup`, value carried on the event),
  `change`, `clear`, `key_down` (Enter submits), `focus`/`blur`,
  `submit`, plus raw `dispatch_event`/`fire_event`. Named handlers
  (`.on_named("click", "save", ..)`, `.handler_id(..)` stubs) are
  recorded in a fired-event log: `assert_fired_handler("save")`.
- **Matchers** — `expect(&element).to_have_text_content(..)`,
  `to_have_class`, `to_have_attribute`, `to_be_disabled` /
  `to_be_enabled`, `to_be_visible`, `to_have_value`, `to_be_checked`,
  `to_have_role`, `to_have_accessible_name`, `to_be_empty`,
  `to_have_child_count`; `.not()` negates, `check_*` forms return
  `Result` with a readable diff. `screen.assert_in_document(&el)`
  checks presence in the current render.
- **Snapshots** — `pretty(&tree)` is deterministic (sorted attrs,
  merged class/style, handlers as `on:click="save"`).
  `assert_snapshot(&tree, "..")` compares inline with a line diff;
  `screen.assert_snapshot_file("name")` compares against
  `tests/snapshots/name.snap` (override the directory with
  `REDIV_SNAPSHOT_DIR`). A missing file is created and passes;
  `REDIV_UPDATE_SNAPSHOTS=1` rewrites existing ones.
- **Fake timers** — `FakeTimers`: `set_timeout` / `set_interval`
  (drift-free), `advance(ms)`, `run_pending`, `run_all`,
  `advance_to_next`, `clear*`, with a loop guard so a runaway
  interval fails the test instead of hanging it. Callbacks may
  schedule and clear timers, including themselves.
- **Mocks** — `MockFn`: recording closure with `stub(value)`,
  `sequence(vec![..])` (last value repeats), or a real
  implementation; `calls()`, `called_with(..)`,
  `assert_called_times(..)`, and `as_event_handler()` /
  `as_event_recorder()` adapters. `spy()` is the unit stub.

```rust
use rediv_testing::{el, expect, render};
use std::cell::Cell;
use std::rc::Rc;

let count = Rc::new(Cell::new(0));
let in_component = count.clone();
let mut screen = render(move || {
    let count = in_component.clone();
    el("button")
        .child(format!("Clicked {} times", count.get()))
        .on_click(move |_| count.set(count.get() + 1))
        .build()
});

let button = screen.get_by_role_named("button", "Clicked 0 times");
screen.click(&button);
expect(&screen.get_by_role("button")).to_have_text_content("Clicked 1 times");
```

## Rediv integration (wasm32)

With the default `rediv` feature, on wasm32 `from_runtime_node(&node)`
converts a real runtime `Node` into a `VNode`, and
`render_rediv(component)` mounts a real component closure for
querying/snapshotting. Converted handlers are recording stubs named
after their event: the real closures expect a browser `Event`, so
clicking asserts the wiring, not the behaviour. Disable default
features (`default-features = false`) for the pure core on any
target.

## Example

```sh
cargo run -p rediv-testing --example counter_test
```

a counter, a form with a mock assertion, and fake timers in one
native program.

## Honest limits

- **This is not a browser.** It tests virtual trees and component
  logic natively: no DOM, no layout, no CSS cascade, no geometry.
  `to_be_visible` is a tree check (`hidden`, `aria-hidden`,
  `display: none`, `visibility: hidden`, `input[type=hidden]`,
  including ancestors), not "a user could see it".
- **No event bubbling.** Handlers fire on the target element only,
  plus the documented behaviours (checkbox/radio change, form
  submit, label forwarding, Enter-to-submit). A parent `on_click`
  will not see a child click.
- **ARIA is approximated.** Implicit roles cover common HTML;
  accessible-name precedence is a practical subset of accName
  (placeholder counts as a name, scoped `header`/`footer` rules and
  name-from-content for exotic roles are not modelled).
- **Element handles are path-based.** Clicking the same handle
  across re-renders works while the element stays in place; after a
  structural change the path may point elsewhere, which is reported
  as a stale handle (tag mismatch) rather than silently clicking
  the wrong thing — re-query to be safe.
- **Single-threaded.** `Rc`-based like the Rediv runtime; handles
  are neither `Send` nor `Sync`.
- **File snapshots trust the filesystem.** A missing snapshot is
  created and passes, so review new `.snap` files before committing
  them; in CI a missing file usually means it was never committed.

## License

MIT OR Apache-2.0, like the rest of Rediv.
