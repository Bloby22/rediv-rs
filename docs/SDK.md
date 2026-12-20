# The Rediv SDK

Rediv is no longer just a runtime: it is a small SDK for building web
and desktop interfaces in Rust. This page is the map. One dependency —
`rediv-sdk` — brings in every library behind feature flags, the `rediv`
CLI builds and serves your app, and the VS Code extension gives `.rsx`
files IntelliSense and syntax highlighting.

> **Honest status.** Rediv is early (0.x) and not published on
> crates.io yet: depend on this repository by path or git. The general
> `.rsx` compiler (lexer/parser/codegen) and the CLI transpiler are
> still being built; the counter example uses its own mini-transpiler.
> The library crates below are real, tested pure-Rust cores, with
> browser integration compile-checked for `wasm32-unknown-unknown`.
> APIs may change between 0.x releases.

## Quick start

```toml
[dependencies]
rediv-sdk = { path = "crates/rediv-sdk" }
```

```rust
use rediv_sdk::prelude::*;

fn page() -> String {
    let button = ui::Button::new("Save").variant(ui::Variant::Primary);
    let icon = icons::icons::CHECK.svg(icons::IconProps::new().size(16));
    format!("{}{}", button.to_html(), icon)
}
```

The default `app` preset enables `core`, `ui`, `router`, `state`,
`form`, `fetch`, `icons`, `tailwind` and `animation`. Use
`features = ["full"]` for absolutely everything (adds `postcss`,
`sass`, `testing`, `devtools`), or `default-features = false` plus
individual features for a minimal tree. Every crate also works
standalone.

## The pieces

### Core: runtime, compiler, CLI — `rediv` (`core`)

Components are Rust functions returning `Element`; `use_state`,
effects, context and event closures live in the runtime prelude,
re-exported through `rediv_sdk::prelude`. The same components target
the browser (`web` feature, WebAssembly) or a Tauri desktop shell
(`tauri` / `desktop`). The `rediv` binary provides `init`, `dev`,
`build`, `check`, `fmt`, `clean`, `doctor` and `tauri` commands.
See the root [README](../README.md) for the `.rsx` syntax guide and
the honest project-status table.

### UI components — `rediv-ui` (`ui`)

Theme tokens (light/dark, spacing, radius, typography) generating CSS
custom properties, plus Button, Badge, Alert, Card, Avatar, Progress,
Spinner, Skeleton, Divider, Input/Textarea/Select/Checkbox/Switch/
Field with aria wiring, Breadcrumb, Tabs, Accordion, Pagination,
Tooltip, Modal and ToastQueue. Builders produce an `ElementSpec` that
renders to escaped HTML on any target; on wasm32 the same spec becomes
runtime nodes with handlers. No focus trap or portal manager yet.

### Routing — `rediv-router` (`router`)

Static / `:param` / `*wildcard` patterns with specificity ordering,
percent-decoding, query parsing, guards (allow/redirect/block) with
loop detection, nested routes, URL building, `MemoryHistory`, and
active-link matching. On wasm32: `link`/`nav_link` components,
`navigate`/`replace`/`back`/`forward`, popstate listening.

### State — `rediv-state` (`state`)

`Atom<T>` with subscribers and equality suppression, `Derived<T>`,
reducer `Store` with selectors and middleware, batching, persistence
(local/session storage on wasm), and undo/redo `History<T>`. Atoms
mirror into component `State` so changes re-render.

### Forms — `rediv-form` (`form`)

Named fields with touched/dirty/errors, validators (required, length,
email, URL, numeric range, pattern, custom), cross-field rules,
validate modes, field arrays with per-row errors, typed parsing and
urlencoded serialisation. On wasm32, bound input/textarea/select/
checkbox nodes with aria error wiring.

### Data fetching — `rediv-fetch` (`fetch`)

Request builder (query encoding, headers, JSON/form bodies, bearer/
basic auth, timeout), `Response` with status classification, its own
JSON parser/serializer, retry with backoff and `Retry-After`,
interceptors, TTL cache with stale-while-revalidate, and a query state
machine. Native code runs against a `Transport` trait (`MockTransport`
in tests); wasm uses browser `fetch` with an AbortController timeout.

### Icons — `lucide-rediv` (`icons`)

All 2,199 official Lucide icons from lucide-static data — no custom
SVG. Render as a Rediv component on wasm32
(`icon(CHECK, IconProps::new().size(16))`) or as an SVG string on any
target, with size, stroke, colour, class and accessible-title props,
plus `by_name` lookup with aliases. ISC-licensed shapes; see the
crate's `NOTICE.md`.

### Styling — `rediv-tailwind`, `rediv-postcss`, `rediv-sass`

- **Tailwind** (`tailwind`): `Classes`/`cx!` with tailwind-merge-style
  conflict resolution, and CSS generation from used classes using the
  official Tailwind v4 palette — variants, opacity modifiers,
  arbitrary values, unknown classes reported, never dropped silently.
- **PostCSS** (`postcss`): structural CSS parser and plugin pipeline;
  built-in nesting, custom media, custom properties, autoprefixer,
  `@import` inlining and minify. `Processor::preset()` wires the
  common transforms. No source maps, no Can I Use database.
- **Sass** (`sass`): SCSS compiler — variables, nesting, mixins with
  `@content`, functions, control flow, `@use` modules, `@extend`,
  interpolation, unit arithmetic, built-in colour/math/list/map/
  string functions. No indented `.sass` syntax.

All three can inject their CSS through the runtime on wasm32, or run
at build time with default features disabled.

### Animation — `rediv-animation` (`animation`)

Easing families and a cubic-bezier solver, `Tween` with delay/repeat/
yoyo over an injected clock, keyframes with generated `@keyframes`
CSS, spring physics, timelines (parallel/sequence/stagger), a Player,
FLIP helpers, colour interpolation and reduced-motion support.

### Testing — `rediv-testing` (`testing`)

A native virtual tree mirroring the runtime, queries by role/label/
text/placeholder/test-id with accessible-name resolution, user events
(click, type, change, submit…), matchers with `.not()`, snapshots with
diffs, `FakeTimers` and mocks/spies. It is not a browser: no DOM or
layout.

### Devtools — `rediv-devtools` (`devtools`)

Component-tree registry with key warnings, render profiler with
budget warnings and slowest ranking, state snapshot history with diffs
and time-travel inspection, leveled event log, performance marks and
network records, and text/JSON/HTML session reports. In-app
instrumentation, not a browser extension.

### Editor support — VS Code extension

`editors/vscode` ships the **Rediv RSX** extension (0.3.0):
highlighting for `.rsx` (embedded Rust and CSS included), IntelliSense
for all HTML tags, attributes, ARIA, events and your own
`#[component]` functions, hover signatures, go-to-definition, outline,
folding, diagnostics with quick fixes, and 30 snippets. Install from
the release VSIX:

```sh
code --install-extension rediv-rsx-0.3.0.vsix
```

## Checking what is compiled in

```rust
for module in rediv_sdk::modules() {
    println!("{} {}", module.feature, module.enabled);
}
assert!(rediv_sdk::has_module("ui"));
```

## Development

```sh
cargo test -p rediv-sdk
cargo test -p rediv-sdk --features full
cargo run -p rediv-sdk --features full --example sdk_tour
cargo check -p rediv-sdk --features full --target wasm32-unknown-unknown
```

Commit messages are full English sentences starting with a verb, each
file its own commit. See [CONTRIBUTING.md](../CONTRIBUTING.md).
