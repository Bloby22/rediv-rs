# Counter

A small WebAssembly example that demonstrates Rediv's element builder, event
handlers, and state hook. The counter can be incremented, decremented, and reset;
the UI is rendered again when state changes.

The component in `src/main.rsx` is compiled by this example's `build.rs` into
the runtime builder API and included by `src/lib.rs`.

## Run

Install the WASM target and `wasm-bindgen-cli` if they are not already available:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli
```

From this directory, build the WebAssembly package:

```sh
cargo build --release --target wasm32-unknown-unknown
wasm-bindgen target/wasm32-unknown-unknown/release/rediv_counter.wasm \
  --target web --out-dir pkg
```

Serve this directory over HTTP and open `index.html` through that server. ES
modules and WebAssembly are not available when opening the file directly.
