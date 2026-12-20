# rediv-postcss

PostCSS-style CSS processing for [Rediv](../../README.md), in pure Rust —
no Node, no PostCSS CLI, no build step.

A parser, a plugin pipeline and the transforms people reach for in the
PostCSS ecosystem. `Processor::preset()` wires up the common ones:

```rust
use rediv_postcss::Processor;

let css = ".card { color: red; &:hover { color: blue; } user-select: none; }";
let out = Processor::preset().process(css).unwrap();
assert!(out.css.contains(".card:hover"));
assert!(out.css.contains("-webkit-user-select: none"));
```

## Built-in plugins

| Plugin | PostCSS equivalent | What it does |
| --- | --- | --- |
| `NestingPlugin` | postcss-nested | Flattens `&`, descendant nesting and bubbled `@media`/`@supports` |
| `CustomMediaPlugin` | postcss-custom-media | `@custom-media --small (…);` + `@media (--small)` |
| `CustomPropertiesPlugin` | postcss-custom-properties | Resolves `var(--x, fallback)` against `:root`, cycle-safe |
| `AutoprefixerPlugin` | Autoprefixer | Curated vendor-prefix table, no duplicates, per-vendor switches |
| `ImportPlugin` | postcss-import | Inlines `@import` from an in-memory map, relative paths, cycle detection |
| `MinifyPlugin` | cssnano (safe) | Comments/empty rules out, `#ffffff` → `#fff`, `0px` → `0`, shorthand collapse |

Plugins run in the order they are added, so put `ImportPlugin` first if
imported rules should be transformed too:

```rust
use rediv_postcss::{ImportPlugin, MinifyPlugin, Processor};

let out = Processor::new()
    .use_plugin(ImportPlugin::new().add("reset.css", "* { margin: 0; }"))
    .use_plugin(MinifyPlugin::new())
    .process("@import \"reset.css\"; .a { color: #ffffff; }")
    .unwrap();
assert_eq!(out.css, "*{margin:0}.a{color:#fff}");
```

## Writing a plugin

Implement `Plugin`, or use a closure with `plugin_fn`. The tree mirrors
PostCSS node types (rules, at-rules, declarations, comments), each with
its source line/column, and plugins report non-fatal problems as
warnings on the output:

```rust
use rediv_postcss::{plugin_fn, Processor};

let shout = plugin_fn("shout", |sheet, _ctx| {
    sheet.walk_declarations_mut(&mut |decl| {
        if decl.prop == "color" {
            decl.value = decl.value.to_uppercase();
        }
    });
    Ok(())
});
let out = Processor::new().use_plugin(shout).process(".a { color: red; }").unwrap();
assert!(out.css.contains("RED"));
```

## Runtime injection (wasm32)

With the default `rediv` feature, `install` processes CSS with the
preset and injects it into the document through the Rediv runtime,
replacing any previous injection. `install_with` takes a custom
`Processor`. For production, processing at build time
(`default-features = false`) ships less code.

## Honest scope

This is a subset of PostCSS, not the whole ecosystem. The parser is
structural: it handles nesting, strings, comments and parenthesised
values, but does not validate property names or values (which is also
what lets plugins work with future syntax). Autoprefixer uses a curated
table of prefixes current browsers still need, not a Can I Use database
with browser targets. There is no source-map support.

## Example

```sh
cargo run -p rediv-postcss --example transform_css
```

## License

MIT OR Apache-2.0, like the rest of Rediv. This crate is not affiliated
with or endorsed by the PostCSS team; see [NOTICE.md](NOTICE.md).
