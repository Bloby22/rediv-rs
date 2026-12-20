# rediv-sass

A Sass (SCSS) compiler for [Rediv](../../README.md), in pure Rust —
no Node, no Dart Sass, no build step.

```rust
use rediv_sass::compile;

let scss = "$brand: #7c3aed; .card { color: $brand; &:hover { color: lighten($brand, 10%); } }";
let out = compile(scss).unwrap();
assert!(out.css.contains(".card:hover"));
```

## What is supported

- **Variables** — `$brand: red;` with `!default`/`!global` and block
  scoping; arithmetic with units (`$pad * 2`, `100% - 10%`), comparisons
  and `and`/`or`/`not`.
- **Nesting** — `&` including suffixes (`&-primary`), selector lists,
  nested properties (`font: { family: …; }`), bubbled `@media` with
  query merging.
- **Mixins and functions** — `@mixin`/`@include` with positional and
  keyword arguments, defaults, rest arguments (`$rest...`) and
  `@content`; `@function`/`@return`.
- **Control flow** — `@if`/`@else if`/`@else`, `@for … through/to`,
  `@each` over lists and maps (with destructuring), `@while`.
- **Modules** — `@use "theme"`, `@use "theme" as t`,
  `@use "theme" as *` and `@use "theme" with ($brand: blue)`
  configuration of `!default` variables. Module CSS is emitted once.
  `@import` inlines partials the old way. Sources come from an
  in-memory map, with Sass partial resolution (`_theme.scss`,
  `theme.scss`, `_index.scss`):

```rust
use rediv_sass::Compiler;

let out = Compiler::new()
    .add_source("lib/_theme.scss", "$brand: red !default;")
    .entry("main.scss")
    .compile("@use \"lib/theme\" with ($brand: blue); .a { color: theme.$brand; }")
    .unwrap();
assert!(out.css.contains("color: blue"));
```

- **`@extend`** — including `%placeholder` selectors and `!optional`.
- **Interpolation** — `#{…}` in selectors, strings, property names and
  media queries; bare `$var` in `@media` params and inside `calc()`.
- **Values** — numbers with units, strings, colours, booleans, null,
  space/comma/slash lists and maps.
- **Built-in functions** — colour (`lighten`, `darken`, `mix`, `rgba`,
  `adjust-hue`, …), math (`percentage`, `round`, `min`/`max`, …), list
  (`nth`, `append`, `join`, `index`, …), map (`map-get`, `map-merge`,
  …) and string/introspection helpers. Unknown functions pass through
  as plain CSS with evaluated arguments, so `translate()`, `var()`,
  `calc()` and friends keep working.
- **`@debug`/`@warn`** collect into `Output::warnings`; `@error` fails
  the compile.
- **Output styles** — `Style::Expanded` (default) and
  `Style::Compressed`, which reuses the
  [rediv-postcss](../rediv-postcss/README.md) minifier.

## Runtime injection (wasm32)

With the default `rediv` feature, `install` compiles SCSS and injects
the CSS into the document through the Rediv runtime, replacing any
previous injection. `install_with` takes a configured `Compiler`. For
production, compiling at build time (`default-features = false`) ships
less code.

## Honest scope

This is a subset of Sass, not Dart Sass. There is no indented `.sass`
syntax, no `@at-root`, no selector functions (`selector-nest` and
friends), no `sass:math`/`sass:color` module system (the global
built-ins cover the common cases), and no source maps. `@forward` is
treated as `@use … as *`. Slash is division only with spaces around it
or a dynamic operand, so `font: 12px/1.5` stays a shorthand.

## Example

```sh
cargo run -p rediv-sass --example compile_scss
```

## License

MIT OR Apache-2.0, like the rest of Rediv. This crate is not affiliated
with or endorsed by the Sass team; see [NOTICE.md](NOTICE.md).
