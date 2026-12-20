# rediv-sdk

**The Rediv SDK: one dependency for the whole Rediv stack.**

Rediv is split into focused crates. This crate re-exports all of them
behind feature flags, so an application depends on a single crate and
picks what it needs. It adds no behaviour of its own beyond a module
catalogue (`modules()`, `has_module()`) and `VERSION` — every API is
the API of the underlying crate.

## Usage

```toml
[dependencies]
# Default: the `app` preset (core, ui, router, state, form, fetch,
# icons, tailwind, animation).
rediv-sdk = { path = "crates/rediv-sdk" }

# Everything, including PostCSS, Sass, testing and devtools:
# rediv-sdk = { path = "crates/rediv-sdk", features = ["full"] }

# Minimal: only what you use.
# rediv-sdk = { path = "crates/rediv-sdk", default-features = false,
#               features = ["ui", "icons"] }
```

```rust
use rediv_sdk::prelude::*;

let button = ui::Button::new("Save").variant(ui::Variant::Primary);
let icon = icons::icons::CHECK.svg(icons::IconProps::new().size(16));
let slug = slugify("Hello, Rediv SDK!");
```

Modules keep their namespaces (`ui::Button`, `router::Router`,
`state::Atom`, …) instead of flattening every type into the prelude,
so names never collide. The runtime prelude (`use_state`, `Element`,
helpers like `slugify`) is re-exported when `core` is enabled.

## Modules

| Feature     | Module      | Crate             | What it provides                              |
|-------------|-------------|-------------------|-----------------------------------------------|
| `core`      | `runtime`   | `rediv`           | Runtime, `.rsx` compiler and CLI              |
| `ui`        | `ui`        | `rediv-ui`        | UI components and theme tokens                |
| `router`    | `router`    | `rediv-router`    | Client-side routing, guards, history          |
| `state`     | `state`     | `rediv-state`     | Atoms, derived values, stores, persistence    |
| `form`      | `form`      | `rediv-form`      | Form state, validation, field arrays          |
| `fetch`     | `fetch`     | `rediv-fetch`     | HTTP, JSON, retry, cache, query state         |
| `icons`     | `icons`     | `lucide-rediv`    | All 2,199 Lucide icons, no custom SVG         |
| `tailwind`  | `tailwind`  | `rediv-tailwind`  | Utility classes and CSS generation            |
| `postcss`   | `postcss`   | `rediv-postcss`   | CSS parser, plugin pipeline, transforms       |
| `sass`      | `sass`      | `rediv-sass`      | SCSS compiler with modules and mixins         |
| `animation` | `animation` | `rediv-animation` | Easing, tweens, springs, keyframes, timelines |
| `testing`   | `testing`   | `rediv-testing`   | Virtual-tree queries, events, snapshots       |
| `devtools`  | `devtools`  | `rediv-devtools`  | Tree inspection, render profiling, reports    |

Presets: `app` (default, everything an application ships) and `full`
(`app` + `postcss`, `sass`, `testing`, `devtools`).

Each crate also works standalone — depend on `rediv-ui` directly if
you only want components. The full guide, including the CLI and the
VS Code extension, is in [`docs/SDK.md`](../../docs/SDK.md).

## Example

```sh
cargo run -p rediv-sdk --example sdk_tour
cargo run -p rediv-sdk --features full --example sdk_tour
```

## License

MIT OR Apache-2.0. Icon shapes in `lucide-rediv` are ISC-licensed
Lucide data; see that crate's `NOTICE.md`.
