# Portfolio example

Michal's portfolio — Full Backend Developer and VJ SCUT — built with the
**Rediv SDK** (`crates/rediv-sdk`), one dependency for the whole stack.

It shows the SDK runtime, `.rsx` templates, state (`use_state` project
filter: all / code / music) and the `slugify` helper from the prelude.

| File           | Role                                                       |
|----------------|------------------------------------------------------------|
| `src/main.rsx` | The portfolio component, written in `.rsx` syntax          |
| `build.rs`     | Compiles the `.rsx` component into the runtime builder API |
| `src/lib.rs`   | Includes the generated code and exposes the WASM entry     |
| `index.html`   | Loads the generated `pkg/` bundle in the browser           |
| `Cargo.toml`   | Depends on `rediv-sdk` (`../../crates/rediv-sdk`)          |

## Build and run

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli
cargo build --release --target wasm32-unknown-unknown
wasm-bindgen target/wasm32-unknown-unknown/release/rediv_portfolio.wasm \
  --target web --out-dir pkg
python3 -m http.server 8000
# then open http://localhost:8000
```

Serve over HTTP — ES modules and WebAssembly do not load from `file://`.
