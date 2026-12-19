# rediv-rs

**Rust + JSX-like syntax (`.rsx`) for web and desktop (Tauri).**

Write components in Rust with an `.rsx` template syntax, compile them to the
Rediv runtime builder API, and run the result in the browser as WebAssembly —
or inside a Tauri shell on the desktop.

> ⚠️ **Early development (0.1.0).** The compiler, runtime and CLI are being
> built out and some modules are still placeholders. APIs may change without
> notice. Feedback and experiments are welcome; production use is not
> recommended yet.

## Quick start

Requirements: Rust 1.85 or newer (edition 2024).

```sh
git clone https://github.com/Bloby22/rediv-rs.git
cd rediv-rs

# CLI / compiler (native)
cargo check --no-default-features --features cli
cargo test --no-default-features --features cli

# Library (default `web` feature)
cargo check

# Browser target
rustup target add wasm32-unknown-unknown
cargo check --target wasm32-unknown-unknown
```

Then try the counter example — see
[`examples/counter`](examples/counter/README.md) for build and serve steps.

## A taste of `.rsx`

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

## Features

| Feature     | What it enables                                          |
|-------------|----------------------------------------------------------|
| `web`       | WASM runtime for the browser (default)                   |
| `compiler`  | The `.rsx` compiler                                      |
| `cli`       | The `rediv` command-line tool (implies `compiler`)       |
| `tauri`     | Tauri integration on WASM (implies `web`)                |
| `desktop`   | Native desktop support                                   |

## Project layout

```text
src/
  compiler/   .rsx lexer, parser and code generation
  runtime/    Browser runtime: elements, rendering, state, events
  cli/        The `rediv` command-line tool
  desktop/    Native desktop support
  tauri/      Tauri integration
examples/     Runnable examples (start with examples/counter)
editors/      Editor support (VS Code extension sources)
docs/         Guide and reference documentation
tests/        Integration tests
```

## Documentation

- [Getting started](docs/guide/getting-started.md)
- [Syntax](docs/guide/syntax.md) ·
  [Components](docs/guide/components.md) ·
  [State](docs/guide/state.md) ·
  [Events](docs/guide/events.md) ·
  [Router](docs/guide/router.md) ·
  [Tauri](docs/guide/tauri.md) ·
  [FAQ](docs/guide/faq.md)
- Reference: [CLI](docs/reference/cli.md) ·
  [Architecture](docs/reference/architecture.md) ·
  [Index](docs/reference/index.md)

## Editor support

VS Code extension sources live in [`editors/vscode`](editors/vscode/README.md):
syntax highlighting, snippets and completions for `.rsx` files. Run it from
source with **F5** in VS Code.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for the checks to run before opening a
pull request, and [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) for community
expectations. Security issues go through [SECURITY.md](SECURITY.md), not
public issues.

## License

Licensed under either of [MIT](LICENSE-MIT) or
[Apache-2.0](LICENSE-APACHE), at your option.

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in this project shall be dual licensed as above,
without any additional terms or conditions.
