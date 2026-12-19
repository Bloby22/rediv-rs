# Counter example

A small WebAssembly example that demonstrates Rediv's element builder, event
handlers and state hook. The counter can be incremented, decremented and
reset; the UI re-renders when the state changes, and the count persists
between renders.

## How it works

| File              | Role                                                            |
|-------------------|-----------------------------------------------------------------|
| `src/main.rsx`    | The counter component, written in `.rsx` syntax                 |
| `build.rs`        | Compiles the `.rsx` component into the runtime builder API      |
| `src/lib.rs`      | Includes the generated code and exposes the WASM entry point    |
| `index.html`      | Loads the generated `pkg/` bundle in the browser                |
| `Cargo.toml`      | Depends on `rediv` from the repository root (`../..`)           |

## Prerequisites

Install the WASM target and `wasm-bindgen-cli` if they are not already
available:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli
```

## Build

From this directory (`examples/counter`), build the WebAssembly package:

```sh
cargo build --release --target wasm32-unknown-unknown
wasm-bindgen target/wasm32-unknown-unknown/release/rediv_counter.wasm \
  --target web --out-dir pkg
```

## Run

Serve this directory over HTTP and open `index.html` through that server —
for example with Python:

```sh
python3 -m http.server 8000
# then open http://localhost:8000
```

ES modules and WebAssembly are not available when opening the file directly
(`file://`), so a local HTTP server is required.

## Troubleshooting

- **`wasm-bindgen` version mismatch** — reinstall `wasm-bindgen-cli` so its
  version matches the `wasm-bindgen` crate used by the build:
  `cargo install -f wasm-bindgen-cli`.
- **Blank page** — check the browser console; the most common cause is
  opening `index.html` as a file instead of through the HTTP server, or a
  stale `pkg/` directory from an older build. Rebuild and hard-refresh.
- **Build errors in generated code** — delete `target/` and rebuild so
  `build.rs` regenerates the component from `src/main.rsx`.
