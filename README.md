<div align="center">

<img src="editors/vscode/icon.png" alt="Rediv orange Rust-style tools icon" width="128" height="128">

# rediv-rs

**A small SDK for building web and desktop interfaces in Rust — one `rediv-sdk` dependency behind feature flags, with JSX-like `.rsx` templates, the `rediv` CLI and VS Code support.**

[![Rust](https://img.shields.io/badge/Rust-1.85%2B-orange?logo=rust)](https://www.rust-lang.org/)
[![Edition](https://img.shields.io/badge/edition-2024-blue)](https://doc.rust-lang.org/edition-guide/)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-green)](#license)
[![Status](https://img.shields.io/badge/status-0.3.0%20early%20development-yellow)](#project-status)

</div>

Rediv lets you describe a component the way it looks — markup, state and
event handlers in one Rust function — then compiles that `.rsx` template into
calls to a small runtime builder API. The result runs in the browser as
WebAssembly, or inside a [Tauri](https://tauri.app/) shell on the desktop,
without a JavaScript framework in between.

> [!WARNING]
> **Early development (0.3.0).** The compiler, runtime and CLI are being
> built out, some modules are still placeholders, and APIs may change without
> notice. Experiments and feedback are welcome; production use is not
> recommended yet. See [Project status](#project-status) for an honest map of
> what exists today.

## Contents

- [Why Rediv](#why-rediv)
- [Who Rediv is for](#who-rediv-is-for)
- [A taste of `.rsx`](#a-taste-of-rsx)
- [`.rsx` syntax guide](#rsx-syntax-guide)
- [The builder API without `.rsx`](#the-builder-api-without-rsx)
- [How it works](#how-it-works)
- [Quick start](#quick-start)
- [Feature flags](#feature-flags)
- [The `rediv` CLI](#the-rediv-cli)
- [Runtime building blocks](#runtime-building-blocks)
- [State, hooks and effects](#state-hooks-and-effects)
- [Forms, styling, routing and context](#forms-styling-routing-and-context)
- [Project configuration and generated output](#project-configuration-and-generated-output)
- [Project layout](#project-layout)
- [Editor support](#editor-support)
- [Project status](#project-status)
- [Development](#development)
- [Accessibility](#accessibility)
- [Security notes for applications](#security-notes-for-applications)
- [Performance expectations](#performance-expectations)
- [Roadmap and non-goals](#roadmap-and-non-goals)
- [Stability and versioning](#stability-and-versioning)
- [Frequently asked questions](#frequently-asked-questions)
- [Troubleshooting](#troubleshooting)
- [Contributing](#contributing)
- [License](#license)

## Why Rediv

- **Markup where the logic is.** A component is one Rust function: state,
  handlers and template live together instead of being split across a
  `.rs` file, a template file and a binding layer.
- **Rust all the way down.** Types, ownership and the borrow checker apply to
  your UI code exactly as they do to the rest of your program. Event handlers
  are ordinary closures.
- **No JavaScript framework.** The browser runtime is Rust compiled to
  WebAssembly on top of `wasm-bindgen` / `web-sys`. There is no virtual-DOM
  library shipped from npm and no JS build step for your components.
- **One codebase, two shells.** The same components target the browser
  (`web` feature) or a Tauri desktop window (`tauri` / `desktop` features).
- **Tooling included.** A compiler, a `rediv` command-line tool with a dev
  server, and VS Code support for `.rsx` files live in this repository.

## A taste of `.rsx`

This is the counter from [`examples/counter`](examples/counter/README.md),
trimmed to the essentials:

```rust
use rediv::prelude::*;

#[component]
pub fn render_counter() -> Element {
    let count = use_state(|| 0_u32);
    let increment = count.clone();

    <main class="counter">
        <h1>Counter</h1>
        <output aria-live="polite">{count.get()}</output>
        <button type="button" onclick={move |_| increment.update(|v| *v += 1)}>
            Add one
        </button>
    </main>
}
```

Things to notice:

- `use_state` returns a handle you can clone into handlers; `update` and
  `set` change the value and schedule a re-render.
- `{count.get()}` embeds a Rust expression directly in the markup.
- `onclick={...}` takes a Rust closure — no stringly-typed handler names.
- Attributes such as `class`, `type` and `aria-live` are written as in HTML,
  and the compiler checks the markup structure while it parses.

## Who Rediv is for

Rediv is a good fit today if you:

- want to experiment with JSX-shaped components while staying in Rust;
- are comfortable reading early-stage source code when documentation and
  implementation disagree;
- need a small browser UI, a learning project, or a prototype where a
  full-root re-render is acceptable;
- want to help design the compiler, runtime or CLI before the API hardens.

Rediv is **not** a good fit today if you:

- need a stable, published framework with a compatibility promise;
- need server-side rendering, hydration, routing, data fetching or forms to
  be complete and battle-tested;
- cannot tolerate breaking changes between 0.x releases;
- need measured performance guarantees for large lists or complex pages.

That split is deliberate. The repository documents the direction and the
current state separately, so an attractive example never has to pretend the
whole framework is finished.

## `.rsx` syntax guide

The syntax below is the language the AST is designed to represent and the
subset exercised by the counter example. Because the general compiler is
still being implemented, treat the more advanced forms as the intended
surface rather than a guarantee that every form compiles today.

### Elements and text

Lowercase tags are HTML elements. Text between tags becomes a text node,
and Rust expressions in braces are embedded as children:

```rust
<article class="card">
    <h2>{title}</h2>
    <p>Written in Rust, rendered in the browser.</p>
</article>
```

Void HTML elements such as `input`, `br`, `img` and `hr` follow HTML rules:
they do not take children. The compiler's HTML-rule table records the void
elements and boolean attributes so analysis can reject markup that cannot
mean what it appears to mean.

### Attributes

Attributes come in three forms:

```rust
<input type="text" disabled />
<button class={class_name} aria-label={label}>Save</button>
<button onclick={move |_| save()}>Save</button>
```

- `name="value"` is a literal string attribute.
- `name` on its own is a boolean attribute.
- `name={expression}` evaluates a Rust expression. Event attributes use the
  `on` prefix (`onclick`, `oninput`, `onchange`, …) and receive a closure.
- `{..expression}` is the intended spread form for forwarding a collection
  of attributes; it is represented in the AST, but do not rely on it until
  code generation lands.

Attribute names are written as in HTML (`class`, `aria-label`, `data-id`),
not renamed to Rust identifiers. Values that come from users are still
values: putting them in a normal attribute or text node is different from
injecting raw HTML (see [Security notes](#security-notes-for-applications)).

### Components, fragments and control flow

Capitalised tags and paths such as `<Counter />` or `<ui::Button />` are
intended to call components, while `<>...</>` is a fragment that groups
siblings without adding a DOM element. The AST also models the control-flow
forms a component author expects:

```rust
<>
    {if items.is_empty() {
        <p>No items yet.</p>
    } else {
        <ul>{items}</ul>
    }}
</>
```

List rendering is designed around an explicit key (`key={item.id}`) so a
future patching runtime can tell moved rows from changed rows. Until the
parser and code generator are complete, write production-shaped experiments
against the builder API or the counter example's supported subset, and open
an issue with the `.rsx` you expected to work.

### Style nodes

`<style>` and `<style scoped>` are represented in the AST, and the runtime
has a `style_node(css)` builder plus an `inject_style(id, css)` helper.
Scoped-style rewriting is not finished, so prefer ordinary classes and a
stylesheet you control for anything beyond a demo.

## The builder API without `.rsx`

Every template is meant to compile to ordinary Rust builder calls, and you
can write those calls directly today. This is also the fastest way to check
whether a problem is in the template layer or in the runtime:

```rust
use rediv::prelude::*;

pub fn greeting(name: &str) -> Element {
    el("section")
        .class("card")
        .attr("aria-label", "Greeting")
        .child(el("h2").child(format!("Hello, {name}")).build())
        .child(text("Rendered without a template."))
        .build()
}
```

Useful builder methods include `attr`, `bool_attr`, `class`, `class_if`,
`style`, `key`, `node_ref`, `spread`, `on`, `on_with`, `bind_value`,
`bind_checked`, `child` and `build`. Children accept anything implementing
`IntoNode`: nodes, strings, numbers, `Option<T>` (where `None` renders
nothing), `Vec<T>`, `()` and `bool` (both render nothing, which makes
conditional children ergonomic).

Mount a static tree with `mount("#root", node)`, or a stateful component
with `mount_component("#root", render_fn)`. Keep the returned `MountedApp`
alive for as long as the app should stay on the page: dropping it clears the
root, removes listeners and clears node refs. The counter example stores it
in a `thread_local!` for exactly that reason.

## How it works

```text
  src/main.rsx
       │
       ▼
  ┌─────────────┐   lexer → parser → analysis → code generation
  │  compiler   │   (src/compiler/)
  └─────────────┘
       │  generated Rust: builder-API calls (el, text, fragment, …)
       ▼
  ┌─────────────┐   elements, rendering, events, hooks, router
  │   runtime   │   (src/runtime/, WebAssembly only)
  └─────────────┘
       │
       ▼
  browser DOM  ── or ──  Tauri webview on the desktop
```

1. You write components in `.rsx` files.
2. The intended compiler pipeline transpiles each template into plain Rust
   that calls the runtime builder API. That pipeline is not complete yet:
   the AST, spans, diagnostics and HTML-rule tables exist, while the lexer,
   parser, analysis passes and code generator are still being implemented.
   The counter example therefore carries a small, example-local transpiler
   in its `build.rs` so the runtime can be exercised end to end today; it is
   a demonstration harness, not the finished Rediv compiler.
3. Cargo compiles the generated Rust together with the runtime to
   WebAssembly; `wasm-bindgen` produces the JS glue that loads it.
4. At runtime, a state change schedules the mounted component to render
   again. The current mounter rebuilds the mounted root's DOM from the new
   node tree and replaces its listeners and node refs; the diff types exist,
   but fine-grained DOM patching is not wired into mounting yet. That is
   simple and predictable for small components, and it is also the main
   reason not to treat the current runtime as production-optimised.

Because the generated code is ordinary Rust, compiler errors point at real
Rust types — and you can always drop down to the builder API (`el`, `text`,
`fragment`, `keyed`, …) and write a component without any template at all.

## Quick start

Requirements: **Rust 1.85 or newer** (edition 2024). The pinned toolchain in
[`rust-toolchain.toml`](rust-toolchain.toml) also installs the
`wasm32-unknown-unknown` target.

```sh
git clone https://github.com/rediv-rs/rediv-rs.git
cd rediv-rs

# CLI / compiler (native)
cargo check --no-default-features --features cli
cargo test  --no-default-features --features cli

# Library (default `web` feature, native check)
cargo check

# Browser target
rustup target add wasm32-unknown-unknown
cargo check --target wasm32-unknown-unknown
```

Then run the counter example in your browser — build and serve steps are in
[`examples/counter/README.md`](examples/counter/README.md). It demonstrates
the element builder, event handlers and the state hook, with increment,
decrement and reset controls.

To use Rediv from your own crate, depend on it by path while it is not yet
published to crates.io:

```toml
[dependencies]
rediv = { path = "../rediv-rs" }
```

## Feature flags

Features are target-gated: the compiler and CLI only build natively, the
runtime only builds for WebAssembly. Enabling a feature on the wrong target
simply leaves that module out instead of failing the build.

| Feature    | Default | Target  | What it enables                                            |
|------------|---------|---------|------------------------------------------------------------|
| `web`      | ✅      | WASM    | Browser runtime: elements, rendering, state, events, hooks |
| `compiler` |         | native  | The `.rsx` compiler (lexer, parser, analysis, codegen)     |
| `cli`      |         | native  | The `rediv` command-line tool (implies `compiler`)         |
| `tauri`    |         | WASM    | Tauri integration from inside the webview (implies `web`)  |
| `desktop`  |         | native  | Native desktop support built on Tauri                      |

Common combinations:

```sh
# Work on the compiler or CLI
cargo test --no-default-features --features cli

# Work on the browser runtime
cargo check --target wasm32-unknown-unknown

# Tauri-flavoured web build
cargo check --target wasm32-unknown-unknown --features tauri
```

## The `rediv` CLI

Build the CLI with the `cli` feature:

```sh
cargo run --no-default-features --features cli -- doctor
```

| Command        | Purpose                                                     |
|----------------|-------------------------------------------------------------|
| `rediv init [path]` | Scaffold a new Rediv project (defaults to `.`, alias `new`, `--template <name>`) |
| `rediv dev`    | Build, serve `dist/` and live-reload on change (alias `start`) |
| `rediv serve [directory]` | Live server for a directory, no build, reloads on change |
| `rediv preview [directory]` | Serve a finished build as-is (`--watch` adds reload) |
| `rediv build [path]` | Build into `dist/` (`--debug`, `--out-dir`, `--wasm-opt`) |
| `rediv check`  | Type-check the project without producing a bundle           |
| `rediv fmt`    | Run `cargo fmt --all` (`.rsx` formatting not yet)            |
| `rediv clean`  | Remove generated build output                               |
| `rediv doctor` | Check the local toolchain and report problems               |
| `rediv tauri [action]` | Forward to the Tauri workflow (defaults to `dev`)   |
| `rediv version` | Print the CLI version (`--version` / `-V` too)             |
| `rediv help [command]` | Show help, or help for one command                   |

### Build

`rediv build` produces the deployable bundle in `dist/`:

```sh
rediv build                         # current project, release profile
rediv build examples/vj-scut        # build another project directory
rediv build --debug -o preview      # faster debug build elsewhere
rediv build --wasm-opt              # also run wasm-opt -Oz
rediv preview dist --port 8000      # serve the finished build
```

Cargo compiles the WebAssembly (the exact artifact is read from
Cargo's JSON messages, so workspaces and `CARGO_TARGET_DIR` work),
`wasm-bindgen` generates `dist/pkg/<name>.js` plus the `.wasm`, the
project `index.html` (or `public/index.html`) is copied and pointed
at that bundle, and `public/` assets are copied alongside. Without an
`index.html`, a minimal shell is generated. The bundle is assembled
in a staging directory and `dist/` is replaced only after a
successful build, so a failed build keeps the previous output;
`--no-clean` merges instead of replacing. `--package` selects a
workspace package, `--features` forwards Cargo features, and the
default output can be set with `out_dir = "dist"` in `rediv.toml`.
The command prints every output file with its size and the preview
command. It refuses an `--out-dir` that would replace project
sources. `rediv dev` rebuilds use the debug profile for speed;
`rediv build` is the production bundle.

Server commands (`dev`, `serve`, `preview`) accept `--host <host>`,
`--port <n>` / `-p <n>`, `--open` (open the browser) and `--no-reload`;
`dev` also accepts `--no-build`. Host and port can be set in
`rediv.toml` instead (flags win):

```toml
name = "my-app"
entry = "src/main.rsx"
host = "127.0.0.1"
port = 8080
```

> The CLI surface is young: command names are stable enough to document, but
> flags and output may still change between releases. Run `rediv doctor`
> first when a build misbehaves — it checks the toolchain the pipeline needs.

### Live server and live reload

`rediv dev` builds once, serves `dist/`, watches the project sources
(ignoring `dist/`, `target/`, `.git/`, `.rediv/`, `node_modules/`) and
rebuilds on every debounced change. The server injects a small
live-reload client into served HTML; it listens on a server-sent-events
stream at `/__rediv/livereload` and reloads the page after a successful
rebuild. A failed rebuild does not reload — the last working page stays
on screen and the error is shown as an overlay.

`rediv serve [directory]` is the same live server without the build
step: it serves a directory as static files with SPA fallback and
reloads the browser when a file changes, which makes it a replacement
for `python -m http.server` while editing built output:

```sh
rediv serve examples/vj-scut --port 8000 --open
```

Without a directory, `serve`/`preview` use the project `dist/` when it
exists, otherwise the current folder when it contains `index.html`.
`preview` serves a finished build exactly as it is; add `--watch` for
live reload, or `--no-reload` to `serve`/`dev` to disable injection and
watching entirely. Unknown extensionless paths fall back to
`index.html` for client-side routing, while a missing asset (`.js`,
`.wasm`, …) stays a real 404, and path traversal outside the served
directory is refused. Responses send `Cache-Control: no-store` so the
browser always sees the latest build.

## Runtime building blocks

Everything below is re-exported from `rediv::prelude` on the WASM target:

| Area       | Building blocks                                                        |
|------------|------------------------------------------------------------------------|
| Elements   | `Element`, `Node`, `el`, `text`, `fragment`, `keyed`, `style_node`     |
| Components | `Component`, `Props`, `Children`, `mount`, `mount_component`           |
| State      | `use_state` / `State`, `Signal`, `Store`, `Memo`                       |
| Hooks      | `use_effect`, `use_future`, `use_ref`, `node_ref`                      |
| Context    | `provide_context`, `use_context`                                       |
| Events     | `EventOpts` plus delegated mouse, keyboard and input handling          |

The runtime source is organised by concern under `src/runtime/` — `render/`
(diffing, patching, mounting, hydration), `state/`, `hooks/`, `events/`,
`forms/`, `router/` and `core/` (scheduler, timers, storage, logging).

## State, hooks and effects

`use_state(|| initial)` returns a cloneable `State<T>` handle:

- `get()` clones the current value out (so `T: Clone` for reads);
- `set(value)` replaces it;
- `update(|value| ...)` mutates it in place;
- clones share the same underlying value, which is how event handlers
  capture a handle with `move` and still update the component.

Hooks are positional, like in other component frameworks. Call them in the
same order on every render, do not call them conditionally, and do not
change the type stored at a hook position between renders — the hook
context panics with the position when that happens, because silently
reinterpreting the slot would be worse.

`use_effect(effect)` queues a one-shot effect to run after the render that
registered it. There is no dependency array and no cleanup return value
yet, so write effects that are safe to run after every render that reaches
them, and guard one-time work yourself if it must happen once.
`use_future(future)` spawns a future on the browser's local executor with
`wasm-bindgen-futures`; it does not suspend rendering or provide a loading
state. `use_ref(value)` returns an `Rc<RefCell<T>>` for mutable values that
should not trigger a render, and `node_ref()` gives a handle that the
runtime fills with the DOM element and clears when it leaves the tree.

`Signal<T>` and `Store<T>` are cloneable shared-value containers, and
`Memo<T>` currently computes its value once at construction. They do **not**
subscribe components to changes today: changing a signal or store does not
by itself re-render anything. Use `use_state` for values the UI must react
to, and treat the others as plain shared storage until reactivity lands.

## Forms, styling, routing and context

- **Forms.** `El::bind_value(value, setter)` sets the `value` attribute and
  calls `setter` with the string value on `input`; `bind_checked(checked,
  setter)` does the same for checkboxes on `change`. Validation, touched
  state and submission handling are application code for now.
- **Styling.** Use `class` / `class_if` for classes, `style(name, value)`
  for inline declarations, `style_node(css)` for a `<style>` element, or a
  normal external stylesheet. A `class` attribute and builder classes are
  merged; a `style` attribute and builder styles are combined in order.
- **Routing.** `runtime::router` contains path matching with `:param`
  segments, `current_path()`, `navigate(path)` (History `pushState`) and a
  `Link` type. It is a foundation, not a complete router: there is no
  nested-route rendering, guard, loader or scroll-restoration story yet.
- **Context.** `provide_context(value)` / `use_context::<T>()` pass a
  cloneable value down without threading it through every component.
  Prefer explicit props for data only one child needs; context is for
  genuinely ambient values such as a theme or a session handle.
- **Browser services.** `runtime::core` groups the scheduler, timers,
  local/session storage helpers, logging, a panic hook and HTTP types.
  Check the module you plan to use before depending on it — several are
  thin wrappers and some are still skeletal.

## Project configuration and generated output

The CLI discovers a project by walking up from the current directory to the
first folder containing `rediv.toml` or `Cargo.toml`. `rediv.toml` is
currently a deliberately small `key = "value"` file; the recognised keys
are `name`, `entry`, `host` and `port`:

```toml
name = "my-app"
entry = "src/main.rsx"
```

Unknown keys are ignored, comments start with `#`, and malformed lines are
reported with their line number. Do not treat this as full TOML yet —
tables, arrays and nested values are not parsed.

What the commands produce today:

| Command | Output / side effects |
|---------|-----------------------|
| `rediv init [path]` | Creates `rediv.toml`, `Cargo.toml`, `src/main.rs`, `src/main.rsx` and `public/index.html`; refuses to overwrite existing files. The scaffold is a starting point, not a complete runnable app yet. |
| `rediv doctor` | Checks that the `wasm32-unknown-unknown` target is installed and `wasm-bindgen` is on `PATH`. |
| `rediv check` | Ensures the WASM target exists, then runs `cargo check` in the project root. |
| `rediv build [path]` | Builds the WASM binary (release by default, `--debug` for the dev profile), runs `wasm-bindgen --target web` into `dist/pkg/`, copies the project/`public/` `index.html` pointed at the bundle (or generates one), copies `public/` assets, and reports file sizes. Output is staged and replaced only on success; `--out-dir`, `--package`, `--features`, `--wasm-opt` and `--no-clean` are supported. It does not transpile `.rsx` yet. |
| `rediv dev` | Runs the build, serves `dist/` (default `127.0.0.1:8080`) with SPA fallback, watches sources, rebuilds on change and live-reloads the browser; a failed rebuild shows an error overlay. `--no-build` serves the existing `dist/`, `--no-reload` disables watching and injection. |
| `rediv serve [directory]` | Serves a directory (default: project `dist/`, else a folder containing `index.html`) without building; watches it and live-reloads on change. |
| `rediv preview [directory]` | Like `serve`, but without watching unless `--watch` is given. |
| `rediv fmt` | Runs `cargo fmt --all` in the current directory. It does not format `.rsx` files yet. |
| `rediv clean` | Removes `.rediv/generated`, `.rediv/cache` and `dist` from the project root. |
| `rediv tauri [dev\|build]` | Forwards to `cargo tauri dev` / `cargo tauri build` in the project root; other actions are rejected. |

Unknown commands and unknown flags are an error with a hint, never a
guess; `rediv help <command>` documents each command's flags.
Generated output belongs in `dist/` and `.rediv/` — keep both out of
version control, and never edit generated files by hand.

## Project layout

```text
src/
  compiler/   .rsx compiler
    frontend/   lexer, tokens, AST, spans, diagnostics, source maps
    parser/     elements, attributes, expressions, control flow, fragments
    analyze/    component, props, HTML-rule and accessibility checks
    codegen/    Rust code generation for the builder API
  runtime/    Browser runtime (WASM only)
    render/     virtual DOM, diff, patch, mount, hydrate
    state/      state hook, signals, store, memoisation
    hooks/      effects, futures, refs
    events/     delegation, mouse, keyboard, input
    forms/      form binding helpers
    router/     history, routes, params, links
    core/       scheduler, timers, storage, HTTP, logging
  cli/        The `rediv` command-line tool
    commands/   init, dev, build, check, fmt, clean, doctor, tauri
    pipeline/   transpile, cargo, bindgen, HTML, assets, cache
    server/     dev server, live reload, SPA fallback, error overlay
  tauri/      Tauri integration from the webview (WASM)
  desktop/    Native desktop support
crates/
  lucide-rediv/  All 2,199 Lucide SVG icons as Rediv components (see its README)
  rediv-tailwind/  Tailwind-style utility classes: merging + CSS generation (see its README)
  rediv-postcss/   PostCSS-style CSS processing: parser, plugins, autoprefixer (see its README)
  rediv-sass/      Sass (SCSS) compiler: variables, mixins, modules, functions (see its README)
  rediv-router/    Client-side routing: patterns, guards, history, links (see its README)
  rediv-state/     Reactive state: atoms, derived values, stores, persistence (see its README)
  rediv-form/      Form state and validation with bound DOM nodes (see its README)
  rediv-fetch/     Fetch-style HTTP: client, retry, cache, query state (see its README)
  rediv-ui/        UI components: theme tokens, buttons, forms, overlays (see its README)
  rediv-animation/ Animation: easing, tweens, springs, keyframes, timelines (see its README)
  rediv-testing/   Testing utilities: queries, user events, snapshots, fake timers (see its README)
  rediv-devtools/  Developer tools: tree inspector, render profiler, logs, reports (see its README)
  rediv-sdk/       The Rediv SDK: one crate re-exporting every library behind feature flags
examples/     Runnable examples (counter, portfolio)
editors/      Editor support (VS Code extension sources)
templates/    Project templates used by `rediv init` (web, tauri)
benches/      Reserved benchmark entry points (parser, diff)
tests/        Integration tests (lexer, parser, codegen, analysis, CLI)
```

## The Rediv SDK

Rediv is a small SDK, not just a runtime. Depend on one crate and pick
what you need by feature flag:

```toml
[dependencies]
rediv-sdk = { path = "crates/rediv-sdk" }   # app preset
# rediv-sdk = { path = "crates/rediv-sdk", features = ["full"] }
```

```rust
use rediv_sdk::prelude::*;

let button = ui::Button::new("Save").variant(ui::Variant::Primary);
let icon = icons::icons::CHECK.svg(icons::IconProps::new().size(16));
```

The default `app` preset brings the runtime, UI components, router,
state, forms, fetch, all 2,199 Lucide icons, Tailwind utilities and
animation; `full` adds PostCSS, Sass, testing and devtools. Every
crate also works standalone. The full map — modules, presets, CLI and
editor support, with honest limits — is in [docs/SDK.md](docs/SDK.md).

## Editor support

<img src="editors/vscode/icon.png" alt="Rediv icon" width="20" height="20"> VS Code extension sources live in [`editors/vscode`](editors/vscode/README.md):
syntax highlighting, snippets, completions for tags, attributes and event
handlers, and language configuration (bracket matching, auto-closing pairs,
comment toggling) for `.rsx` files.

The extension is not on the Marketplace yet. To try it, open
`editors/vscode` in VS Code, press **F5** to launch an Extension Development
Host, and open an `.rsx` file such as
[`examples/counter/src/main.rsx`](examples/counter/src/main.rsx).

## Project status

An honest snapshot for 0.3.0:

| Part              | State                                                                 |
|-------------------|-----------------------------------------------------------------------|
| `.rsx` compiler   | AST, spans, diagnostics, source-map types and HTML-rule tables exist; lexer, parser, most analysis and codegen are not implemented yet |
| Browser runtime   | Elements, full-root re-rendering, state, effects and events work in the counter example; diff/patch, hydration and several helpers are incomplete |
| CLI               | Argument parsing with flags and per-command help, project discovery, config loading, doctor, clean, fmt forwarding, WASM build/bindgen/assets, and a live server (`dev`/`serve`/`preview`) with file watching, rebuilds, live reload and an error overlay; RSX transpilation and a complete scaffold are not finished |
| Tauri / desktop   | Integration modules exist; treat as experimental                      |
| VS Code extension | Highlighting, snippets and completions run from source; not published |
| crates.io         | Not published yet — depend on the repository by path or git           |

If you try Rediv and something breaks, that is useful signal at this stage —
please open an issue with a minimal `.rsx` example (see
[CONTRIBUTING.md](CONTRIBUTING.md)).

## Development

Run the same checks before opening a pull request:

```sh
cargo fmt --check
cargo clippy --no-default-features --features cli -- -D warnings
cargo test --no-default-features --features cli
cargo check --target wasm32-unknown-unknown
```

Benchmark entry points are reserved in `benches/` (`parser.rs` and
`diff.rs`), but they do not contain benchmark cases yet, so there are no
meaningful benchmark numbers to quote. Do not add a performance claim to
documentation until a benchmark actually measures it.

See [CONTRIBUTING.md](CONTRIBUTING.md) for setup details, commit-message
style and the review process, and [CHANGELOG.md](CHANGELOG.md) for what
changed between versions.

## Troubleshooting

- **`wasm-bindgen` version mismatch** — the CLI and the crate must agree.
  Reinstall the CLI so it matches the crate in `Cargo.lock`:
  `cargo install -f wasm-bindgen-cli`.
- **Blank page in the example** — ES modules and WebAssembly do not load
  from `file://`. Serve the example directory over HTTP and hard-refresh;
  a stale `pkg/` directory from an older build is the other usual suspect.
- **Errors in generated code** — delete `target/` and rebuild so the
  component is regenerated from its `.rsx` source.
- **A feature seems to do nothing** — check the target column in the
  [feature table](#feature-flags): `compiler`/`cli`/`desktop` are native-only
  and `web`/`tauri` are WASM-only, by design.
- **Anything else** — run `rediv doctor`, then open an issue with its output,
  your `rustc --version`, and a minimal example that reproduces the problem.

## Accessibility

Rediv renders real HTML elements, so accessibility is mostly the
accessibility of the markup you write — which is good news, because the
usual rules apply unchanged:

- Use semantic elements (`main`, `nav`, `button`, `label`, headings in
  order) instead of clickable `div`s.
- Give every interactive element an accessible name; use `aria-label` only
  when visible text cannot do the job, as in the counter's icon button.
- Announce changing values that matter with `aria-live`, and do not move
  focus on re-render — remember the current runtime rebuilds the mounted
  root, so focus inside it can be lost when state changes. That limitation
  matters for forms and is a reason to test with a keyboard, not only a
  mouse.
- Keep colour contrast, visible focus styles and reduced-motion handling
  in your stylesheet; the runtime does not inject a theme.

The compiler's analysis folder reserves accessibility checks
(`src/compiler/analyze/a11y.rs`), but they are not implemented yet, so
nothing currently warns you about a missing label or an invalid nesting.

## Security notes for applications

- Text children and normal attributes are set as text/attribute values, not
  parsed as HTML. `inner_html(...)` and `style_node(...)` are the explicit
  escape hatches: never pass unsanitised user input to them, exactly as
  with `innerHTML` in JavaScript.
- Event handlers are Rust closures, so there is no string-evaluated handler
  path; the risk to manage is what your handler does with untrusted data.
- The live server binds to `127.0.0.1:8080` by default and serves the
  project's `dist/` (or the directory given to `serve`/`preview`). It is a
  local development tool, not a production server: `--host 0.0.0.0` exposes
  it to your network, so do not do that on untrusted networks, and do not
  put secrets in `public/` assets, which the build copies verbatim.
- `rediv clean` and the build pipeline write inside the project root
  (`dist/`, `.rediv/`). Review a project before running CLI commands in it,
  as you would with any build tool that executes `build.rs` and Cargo.
- Found a vulnerability in Rediv itself? Report it privately following
  [SECURITY.md](SECURITY.md), not in a public issue.

## Performance expectations

There are no published benchmarks yet, and the current design trades
simplicity for speed in known places:

- a state change re-renders the mounted component and rebuilds its root DOM
  instead of patching only what changed;
- listeners are recreated with the tree rather than delegated globally;
- `State::get()` clones the value, so keep state values small or wrap large
  data so cloning is cheap.

The release profile in `Cargo.toml` already optimises for size
(`opt-level = "s"`, LTO, one codegen unit, `panic = "abort"`, stripped),
which helps download size but says nothing about runtime speed. Measure
your own page before optimising, and treat any future benchmark numbers in
this README as tied to the commit and hardware that produced them.

## Roadmap and non-goals

Near-term work, roughly in dependency order:

1. Finish the `.rsx` compiler: lexer, parser, analysis and code generation
   against the existing AST, with diagnostics that point at the source.
2. Wire transpilation into the CLI build and dev pipeline so `rediv build`
   compiles templates instead of only bundling a WASM binary.
3. Replace full-root rebuilding with diff/patch rendering that preserves
   focus, selection and uncontrolled form state.
4. Fill in the integration tests and benchmarks whose files are currently
   empty, so behaviour claims are backed by executable checks.
5. Complete the scaffold, router, forms and Tauri paths, then
   publish to crates.io and the VS Code Marketplace when the API is ready
   to be depended on.

Non-goals for now: server-side rendering and hydration as a headline
feature, a JavaScript compatibility layer, a component library, and
guaranteeing API stability before 1.0.0. Proposals in those areas are still
welcome as issues — they just need design discussion before code.

## Stability and versioning

Rediv follows Semantic Versioning with the usual pre-1.0.0 caveat: while
the version is `0.x`, minor releases may break APIs, and breaking changes
are called out in [CHANGELOG.md](CHANGELOG.md) under **Changed** or
**Removed**. Pin an exact revision when you depend on the repository by
git, and read the changelog before updating. The `.rsx` syntax, CLI flags
and generated-code shape are all allowed to change until 1.0.0; the goal is
to make each change explicit, not to avoid change altogether.

## Frequently asked questions

**Is Rediv published on crates.io?**
Not yet. Depend on it by path for local work or by git revision for a
shared experiment.

**Do I need Node.js?**
No JavaScript framework or npm build step is involved. You need Rust, the
`wasm32-unknown-unknown` target, and `wasm-bindgen-cli` for browser builds;
`rediv doctor` checks the last two.

**Does `.rsx` compile today?**
The counter example compiles its template through a small example-local
transpiler in `build.rs`. The general compiler in `src/compiler/` has its
AST, spans, diagnostics and HTML tables, but the lexer, parser and code
generator are still being written, and the CLI transpiler reports that
honestly instead of pretending.

**Why did my input lose focus / value after typing?**
Because the mounted root is rebuilt on re-render today. Controlled inputs
should round-trip their value through state (`bind_value`), and even then
focus preservation is a known limitation until patching lands.

**Can I use Rediv without templates?**
Yes — the builder API (`el`, `text`, `fragment`, …) is public and is what
templates compile to.

**Does it work on the desktop?**
Tauri integration modules and CLI forwarding exist, but treat the desktop
path as experimental and verify it with your own Tauri setup.

**How do I report a bug well?**
A minimal `.rsx` or Rust example, what you expected, what happened, and
your `rustc --version`, feature flags and target. See
[CONTRIBUTING.md](CONTRIBUTING.md).

## Contributing

Contributions are welcome — bug reports with a minimal `.rsx` example, small
fixes, tests and documentation improvements are especially valuable while
the project is young.

- [CONTRIBUTING.md](CONTRIBUTING.md) — setup, checks, commit style, PR process
- [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) — community expectations
- [SECURITY.md](SECURITY.md) — how to report vulnerabilities privately
- [CHANGELOG.md](CHANGELOG.md) — release history

## License

Licensed under either of [MIT](LICENSE-MIT) or
[Apache-2.0](LICENSE-APACHE), at your option.

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in this project shall be dual licensed as above,
without any additional terms or conditions.
