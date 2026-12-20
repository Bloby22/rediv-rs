# rediv-devtools

Developer tools for [Rediv](../../README.md), in pure Rust — no
external dependencies in the core.

This is an **in-app instrumentation library, not a browser
extension**. Nothing is injected into a page automatically, no
render loop is hooked, and there is no devtools protocol. Your app
reports what happens — mounts, renders, state changes, actions,
requests — and this crate records, aggregates and renders it back
as a text report, a JSON string, or a self-contained HTML overlay
panel you can show inside the app.

Every timestamp is **injected** by the caller in milliseconds (e.g.
`performance.now()` in the browser, a fake clock in tests). The core
never reads a clock, so it behaves identically on native and wasm
and is fully testable natively.

- **`ComponentTree`** — registry of mounted components: register on
  mount, update props/state snapshots on re-render, unregister
  (subtree) on unmount. Traversal, ancestors/descendants, find by
  name, search, count by name, pretty-printing, and structural
  warnings: duplicate keys among siblings, list items
  (`in_list(true)`) without keys, orphan parents, parent cycles.
  `NodeSnapshot` is the plain inspectable tree shape runtime nodes
  convert into.
- **`RenderProfiler`** — render events with reasons
  (`Mount`/`Update`/`Parent`/`Props`/`State`/`Context`/`Manual`),
  per-component aggregates (count, total/avg/min/max/last, mounts vs
  updates), slowest rankings, a per-render budget with warnings,
  reason counts, and a flamegraph-style text report (indented by
  depth, bar proportional to duration).
- **`StateInspector`** — named state snapshots in a bounded history,
  latest/at-time lookup, diffs between snapshots
  (added/removed/changed keys), and a time-travel cursor
  (`step_back`/`step_forward`/`jump_to`, diff at cursor).
  Inspection only: it never writes state back into the app.
- **`EventLog`** — bounded ring-buffer log with levels
  (`Debug`/`Info`/`Warn`/`Error`), categories, filtering by
  level/category/substring, and structured `ErrorRecord`s for
  captured errors/panics (kept separately and mirrored as `ERROR`
  entries). It does not install a panic hook; forward what you
  caught.
- **`PerformanceMarks`** — `performance.mark`-style marks (repeated
  names keep all marks, latest wins) and measures between them.
- **`NetworkLog`** — request records (method, URL, status,
  duration, error, body sizes) with failed/slowest queries and
  summary stats. Records only: this crate performs and intercepts
  no networking; your fetch layer reports finished requests.
- **`Devtools`** — one session holding all of the above, with
  configurable capacities, an enable/disable flag (disabled =
  recording no-ops, data stays readable), and `report_text()` /
  `report_json()` (hand-rolled JSON, no serde) / `overlay_html()`
  (self-contained `<style>` + markup, no scripts) export.
- **`global`** — a thread-local session for sprinkle-anywhere
  instrumentation (`global::record_render(...)`, `global::info(...)`,
  …). It starts enabled in debug builds and disabled in release
  builds; call `global::enable()` to opt in explicitly.

Props/state values are `Snapshot`s — ordered `key = value` string
pairs you format at the call site, since devtools cannot inspect
arbitrary Rust values.

```rust
use rediv_devtools::{
    ComponentId, ComponentInfo, Devtools, LogLevel, RenderReason, Snapshot,
};

let mut devtools = Devtools::new();
devtools.register_component(ComponentInfo::new(1, "App", None));
devtools.register_component(
    ComponentInfo::new(2, "Counter", Some(ComponentId(1)))
        .with_state(Snapshot::from_pairs([("count", "0")])),
);
devtools.record_render("Counter", 10.0, 12.5, RenderReason::Mount);
devtools.record_state("counter", Snapshot::from_pairs([("count", "1")]), 100.0);
devtools.log_entry(LogLevel::Info, "action", "increment", 100.0);

println!("{}", devtools.report_text());
let json = devtools.report_json(); // for a bug report / download
let panel = devtools.overlay_html(); // inject into the page

devtools.disable(); // production: recording becomes a no-op
```

## Rediv integration (wasm32)

With the default `rediv` feature, on wasm32 the bridge connects the
core to the runtime:

- `inspect_node(&Node) -> NodeSnapshot` — convert a runtime node
  tree (tags, keys, attributes, classes, styles, event names, text)
  into the inspectable shape; `component_tree_from_node` goes
  straight to a `ComponentTree` for search/key warnings.
- `overlay_node(&Devtools) -> Node` (and `global_overlay_node`) —
  the HTML overlay as a renderable node (`inner_html`); render it
  next to the app root and re-render when fresh data should show.
  It is a static snapshot, not a live-updating panel.
- `console_report` / `console_global_report` /
  `log_entry_to_console` — mirror the text report / log entries to
  the browser console via the runtime's logging.
- `summary_badge_node` — a small headline-numbers node.

Disable default features (`default-features = false`) for the pure
core on any target.

## Example

```sh
cargo run -p rediv-devtools --example devtools_session
```

A simulated session — mounts, a missing list key, a budget-blowing
render, state diffs, a failed request — printed as text and JSON.

## Honest limits

- **Instrumentation is manual.** Nothing hooks Rediv's render loop,
  state or fetch layer; if the app does not report an event,
  devtools does not see it. There is no browser-extension panel, no
  element picker, and no live updating — the overlay is a snapshot
  you re-render.
- **Values are strings.** Props/state snapshots are formatted by the
  caller; there is no reflection over Rust values and no editing
  props/state from the panel. Time travel inspects history, it does
  not restore app state.
- **No clock, no networking, no panic hook.** Timestamps are
  injected; requests are records your fetch layer hands in; errors
  are records you forward.
- **Bounded by design.** Log/render/state/network storage are ring
  buffers (default 500/1000/200/200); aggregates describe the events
  currently held, and dropped counts tell you when history was
  evicted.
- **Overhead.** Disabled recording is a flag check per call. Enabled
  recording allocates the strings you hand in; formatting snapshots
  at call sites costs whatever you spend formatting them — guard
  expensive snapshot building with `is_enabled()` if it matters.
- **Single-threaded.** The global session is thread-local, like the
  Rediv runtime; each thread has its own.
- **The wasm bridge is compile-checked, not browser-tested.** It
  builds against the runtime's public `Node`/logging API; behaviour
  in a real page (overlay rendering, console output) has not been
  verified in a browser.

## License

MIT OR Apache-2.0, like the rest of Rediv.
