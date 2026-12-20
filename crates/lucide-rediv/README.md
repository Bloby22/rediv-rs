# lucide-rediv

Lucide-style SVG icons for [Rediv](../../README.md), plus plain SVG strings
for anywhere else.

Every icon is a static constant on Lucide's 24x24 stroked grid — no icon
font, no JavaScript, no runtime fetching. The crate ships the complete
[Lucide](https://lucide.dev) set: all 2,199 icons from the official
lucide-static 1.94.0 data, generated into per-letter modules
(`icons::a` … `icons::z`) with no hand-drawn or custom SVG. The older
category modules (`icons::actions`, `icons::arrows`, `icons::interface`,
`icons::status`) remain as re-exports.

## In a Rediv component

The `rediv` feature is on by default; the component exists on wasm32, where
the Rediv runtime lives.

```rust
use lucide_rediv::{icon, icons::CHECK, IconProps};
use rediv::prelude::*;

fn saved_badge() -> Element {
    el("span")
        .class("badge")
        .child(icon(CHECK, IconProps::new().size(16)))
        .child("Saved")
        .build()
}
```

Dynamic names resolve at runtime and fail visibly:

```rust
use lucide_rediv::{icon_by_name, IconProps};

let element = icon_by_name("arrow-right", IconProps::new().size(20));
```

## As an SVG string

Works on every target, with or without Rediv
(`default-features = false` drops the Rediv dependency):

```rust
use lucide_rediv::{icons, IconProps};

let svg = icons::ARROW_RIGHT.svg(IconProps::new().size(20).title("Continue"));
```

## Props

`IconProps` is a builder; defaults match Lucide (24x24, stroke width 2,
`currentColor`).

| Method | Effect |
| --- | --- |
| `.size(px)` | Width and height |
| `.stroke_width(w)` | Stroke width on the 24x24 grid |
| `.color(css)` | Stroke colour; default inherits `currentColor` |
| `.class(name)` | Extra CSS class, after `lucide lucide-<name>` |
| `.title(text)` | Accessible name: `role="img"` + `aria-label` |

Without a title an icon is decorative (`aria-hidden="true"`). Give it a
title when the icon is the only label of a control; leave the title off when
visible text already says the same thing, so screen readers do not hear it
twice.

## Looking icons up

- Constants: `lucide_rediv::icons::CHECK`, `ARROW_RIGHT`, `TRASH_2`, …
  grouped in `icons::arrows`, `icons::actions`, `icons::interface` and
  `icons::status`, and re-exported flat from `icons`.
- `icons::ALL` lists every shipped icon, for pickers and galleries.
- `icons::by_name("arrow-right")` resolves a Lucide name at runtime. It
  accepts `_`/space separators, any case, and a few pre-rename aliases
  (`alert-circle`, `check-circle`, `edit`, `trash`).

List what is shipped, or print one icon's markup:

```sh
cargo run -p lucide-rediv --example list_icons
cargo run -p lucide-rediv --example list_icons -- arrow-right
```

## Adding an icon

Define the shapes in the matching category file under `src/icons/` (paths,
circles, lines, polylines, polygons and rects on the 24x24 grid, stroked
with round caps and joins), then add the constant to `icons::ALL`. The
tests check that every listed icon has a unique kebab-case name, at least
one shape, and renders a complete `<svg>`.

## License

ISC, the same license as Lucide. Icon shapes are derived from the Lucide
project; see [NOTICE.md](NOTICE.md) for attribution and [LICENSE](LICENSE)
for the license text.
