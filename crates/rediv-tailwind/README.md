# rediv-tailwind

Tailwind-style utility classes for [Rediv](../../README.md), in pure Rust —
no Node, no Tailwind CLI, no build step.

Two halves, usable together or apart:

- **Class building** — `Classes` and the `cx!` macro collect utility
  classes and resolve conflicts the way tailwind-merge does: when two
  classes set the same property under the same variants, the later one
  wins. Broader utilities subsume narrower ones added before them
  (`px-2` then `p-4` keeps only `p-4`; `p-4` then `px-2` keeps both).
- **CSS generation** — `generate` turns the classes you actually use into
  a stylesheet with the Tailwind v4 colour palette (the upstream OKLCH
  values), spacing scale and breakpoints.

```rust
use rediv_tailwind::{cx, generate};

let button = cx!(
    "flex items-center gap-2 rounded-lg px-4 py-2",
    "bg-blue-600 text-white",
    "hover:bg-blue-500",
);
let sheet = generate([button.to_string().as_str()]);
assert!(sheet.unknown.is_empty());
```

In a Rediv component the class string drops straight into the builder API:

```rust
el("button").class(cx!("rounded-lg px-4 py-2", (active, "bg-blue-600")))
```

## Runtime injection (wasm32)

With the default `rediv` feature, `install` generates the CSS and injects
it into the document through the Rediv runtime, replacing any previous
injection:

```rust
rediv_tailwind::install(["flex items-center gap-4", "hover:bg-red-500"])?;
```

`install_from_source` scans `.rsx`/`.rs`/`.html` source text for utility
classes instead. For production, generating at build time
(`default-features = false`) ships less code.

## Custom theme

```rust
use rediv_tailwind::{generate_with, DarkMode, Theme};

let theme = Theme::new()
    .color("brand-500", "#7c3aed")
    .breakpoint("tablet", 48.0)
    .dark_mode(DarkMode::Class);
let sheet = generate_with(&theme, ["bg-brand-500 tablet:p-8 dark:bg-slate-900"]);
```

## What is supported

The common utilities: layout (display, position, flex, grid, alignment),
spacing and sizing (including fractions and `size-*`), typography,
colours with opacity modifiers (`bg-red-500/50`), borders and radius,
shadows and rings, gradients (`bg-gradient-to-r from-… via-… to-…`),
opacity, overflow, transitions, transforms (`scale-`, `rotate-`,
`translate-`), blur, and more. Stacked variants work: `hover:`, `focus:`,
`active:`, `disabled:`, `first:`, `odd:`, `dark:`, `sm:`–`2xl:`,
`motion-safe:`, `print:`. So do negative values (`-mt-4`), arbitrary
values (`w-[37px]`, `bg-[#bada55]`, `grid-cols-[1fr_2fr]`) and the
important suffix (`p-4!`).

This is a subset of Tailwind CSS, not the whole framework. Classes the
generator does not recognise are reported in `Generated::unknown` instead
of being silently dropped, so a typo shows up instead of a missing style.
Custom (non-utility) class names pass through `Classes` untouched and are
reported as unknown by `generate`, which is your cue to style them
yourself.

## Example

```sh
cargo run -p rediv-tailwind --example print_css
```

prints the stylesheet for a small component's classes.

## License

MIT OR Apache-2.0, like the rest of Rediv. The colour palette values come
from Tailwind CSS (MIT); see [NOTICE.md](NOTICE.md). This crate is not
affiliated with or endorsed by Tailwind Labs.
