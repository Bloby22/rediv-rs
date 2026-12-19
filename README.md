# rediv-rs

Rust + JSX-like syntax (`.rsx`) for web and desktop (Tauri).

> Early development (0.1.0). The compiler, runtime and CLI are being built out;
> some modules are still placeholders.

## Quick start

```sh
# CLI / compiler (native)
cargo check --no-default-features --features cli
cargo test --no-default-features --features cli

# Library (default web feature)
cargo check
```

## Features

- `web` (default) — WASM runtime for the browser
- `compiler` — `.rsx` compiler
- `cli` — `rediv` command-line tool (implies `compiler`)
- `tauri` — Tauri integration on WASM
- `desktop` — native desktop support

## Editor support

VS Code extension sources live in [`editors/vscode`](editors/vscode).

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
