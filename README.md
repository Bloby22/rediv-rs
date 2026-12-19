<div align="center">

# rediv-rs

**Write web and desktop interfaces in Rust, with JSX-like `.rsx` templates.**

[![Rust](https://img.shields.io/badge/Rust-1.85%2B-orange?logo=rust)](https://www.rust-lang.org/)
[![Edition](https://img.shields.io/badge/edition-2024-blue)](https://doc.rust-lang.org/edition-guide/)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-green)](#license)
[![Status](https://img.shields.io/badge/status-early%20development-yellow)](#project-status)

</div>

Rediv lets you describe a component the way it looks — markup, state and
event handlers in one Rust function — then compiles that `.rsx` template into
calls to a small runtime builder API. The result runs in the browser as
WebAssembly, or inside a [Tauri](https://tauri.app/) shell on the desktop,
without a JavaScript framework in between.

> [!WARNING]
> **Early development (0.1.0).** The compiler, runtime and CLI are being
> built out, some modules are still placeholders, and APIs may change without
> notice. Experiments and feedback are welcome; production use is not
> recommended yet. See [Project status](#project-status) for an honest map of
> what exists today.

## Contents

- [Why Rediv](#why-rediv)
- [A taste of `.rsx`](#a-taste-of-rsx)
- [How it works](#how-it-works)
- [Quick start](#quick-start)
- [Feature flags](#feature-flags)
- [The `rediv` CLI](#the-rediv-cli)
- [Runtime building blocks](#runtime-building-blocks)
- [Project layout](#project-layout)
- [Editor support](#editor-support)
- [Project status](#project-status)
- [Development](#development)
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
  ┌─────────────┐   elements, diffing/patching, events, hooks, router
  │   runtime   │   (src/runtime/, WebAssembly only)
  └─────────────┘
       │
       ▼
  browser DOM  ── or ──  Tauri webview on the desktop
```

1. You write components in `.rsx` files.
2. The compiler (run from a `build.rs`, as in the counter example, or through
   the CLI pipeline) transpiles each template into plain Rust that calls the
   runtime builder API.
3. Cargo compiles the generated Rust together with the runtime to
   WebAssembly; `wasm-bindgen` produces the JS glue that loads it.
4. At runtime, state changes re-render the component and the runtime diffs
   and patches the DOM instead of rebuilding the whole page.

Because the generated code is ordinary Rust, compiler errors point at real
Rust types — and you can always drop down to the builder API (`el`, `text`,
`fragment`, `keyed`, …) and write a component without any template at all.

## Quick start

Requirements: **Rust 1.85 or newer** (edition 2024). The pinned toolchain in
[`rust-toolchain.toml`](rust-toolchain.toml) also installs the
`wasm32-unknown-unknown` target.

```sh
git clone https://github.com/Bloby22/rediv-rs.git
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
| `rediv init [path]` | Scaffold a new Rediv project (defaults to `.`)         |
| `rediv dev`    | Run the development server with live reload                 |
| `rediv build`  | Build the project for production                            |
| `rediv check`  | Type-check the project without producing a bundle           |
| `rediv fmt`    | Format `.rsx` sources                                       |
| `rediv clean`  | Remove generated build output                               |
| `rediv doctor` | Check the local toolchain and report problems               |
| `rediv tauri [action]` | Forward to the Tauri workflow (defaults to `dev`)   |

> The CLI surface is young: command names are stable enough to document, but
> flags and output may still change between releases. Run `rediv doctor`
> first when a build misbehaves — it checks the toolchain the pipeline needs.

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
examples/     Runnable examples (start with examples/counter)
editors/      Editor support (VS Code extension sources)
templates/    Project templates used by `rediv init` (web, tauri)
benches/      Benchmarks for the parser and the diff
tests/        Integration tests (lexer, parser, codegen, analysis, CLI)
```

## Editor support

VS Code extension sources live in [`editors/vscode`](editors/vscode/README.md):
syntax highlighting, snippets, completions for tags, attributes and event
handlers, and language configuration (bracket matching, auto-closing pairs,
comment toggling) for `.rsx` files.

The extension is not on the Marketplace yet. To try it, open
`editors/vscode` in VS Code, press **F5** to launch an Extension Development
Host, and open an `.rsx` file such as
[`examples/counter/src/main.rsx`](examples/counter/src/main.rsx).

## Project status

An honest snapshot for 0.1.0:

| Part              | State                                                                 |
|-------------------|-----------------------------------------------------------------------|
| `.rsx` compiler   | Lexer, parser, analysis and codegen exist and are tested; syntax coverage is still growing |
| Browser runtime   | Elements, rendering, state and events work in the counter example; broader API surface is being filled in |
| CLI               | Commands are wired up; pipeline and dev server are under active development |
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

Benchmarks for the parser and the diff live in `benches/`:

```sh
cargo bench --no-default-features --features cli
```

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
