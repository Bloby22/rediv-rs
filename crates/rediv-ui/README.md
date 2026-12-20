# rediv-ui

UI components for [Rediv](../../README.md), in pure Rust — no external
dependencies in the core.

The crate is layered so most of it works (and is tested) on every
target, native included:

- **Design tokens** — `Theme` with semantic colors (primary, secondary,
  danger, success, warning, neutral, each with its readable `on_*`
  text color), light and dark palettes, a spacing scale, corner radii
  and typography. `Theme::css_variables()` emits `--rediv-*` custom
  properties (`:root` for light, `[data-theme="dark"]` for dark);
  `Theme::stylesheet()` / `Theme::combined_stylesheet()` add the
  component stylesheet written against those variables.
- **Component builders** — `Button`, `Input`, `Textarea`, `Select`,
  `Checkbox`, `Switch`, `Field`, `Badge`, `Alert`, `Card`, `Avatar`,
  `Progress`, `Spinner`, `Skeleton`, `Divider`, `Breadcrumb`, `Tabs`,
  `Accordion`, `Pagination`, `Tooltip`, `Modal` and `ToastQueue`.
  Each builder produces an `ElementSpec` (tag, classes, attributes,
  children as plain data) that renders to escaped HTML anywhere:
  server-side rendering, emails, snapshot tests.
- **Pure state logic** — `TabsState` (ARIA keyboard pattern: arrows
  wrap and skip disabled tabs, Home/End, roving tabindex),
  `AccordionState` (single/multiple open), `ModalState`
  (Escape/backdrop dismissal rules), `pagination_range` (ellipsis
  computation), `place_tooltip` (flip + clamp geometry) and toast
  expiry against an injected millisecond clock. No DOM involved.
- **Rediv integration** — on wasm32 with the default `rediv` feature,
  the `web` module turns the same builders into runtime `Node`s via
  the `el(...)` builder, with handlers attached (`web::button` click,
  `web::input`/`textarea`/`select` value binding, `web::checkbox` /
  `switch` checked state, `web::tabs` / `accordion` / `pagination`
  index/page callbacks, `web::modal` backdrop+close, `web::toast_region`
  dismiss ids, `web::install_styles` / `stylesheet_node` for the CSS).

Class names are semantic — `btn btn-danger btn-lg`, `input is-invalid`,
`badge badge-success badge-pill` — in the same spirit as utility-class
libraries but standalone; no Tailwind required. Extra classes (from
`rediv-tailwind`, say) compose through each builder's `.class(..)`.

```rust
use rediv_ui::{Button, Field, Input, InputType, Size, Variant};

let button = Button::new("Delete account")
    .variant(Variant::Danger)
    .size(Size::Lg);
assert_eq!(
    button.to_html(),
    r#"<button class="btn btn-danger btn-lg" type="button">Delete account</button>"#
);

// Field wires label + hint + error to the control for assistive tech.
let field = Field::new(
    "email",
    "Email",
    Input::new().id("email").input_type(InputType::Email).required(true).spec(),
)
.hint("We never share it")
.error("That email looks incomplete");
let html = field.to_html();
assert!(html.contains(r#"aria-describedby="email-hint email-error""#));
```

In the browser (wasm32, default features):

```rust,ignore
use rediv_ui::{Button, Theme, Variant, web};

fn toolbar() -> Node {
    fragment([
        web::stylesheet_node(&Theme::light()),
        web::button(
            &Button::new("Delete").variant(Variant::Danger),
            || { /* delete clicked */ },
        ),
    ])
}
```

Disable default features (`default-features = false`) for the pure
core with no Rediv dependency; the core works on every target.

## Example

```sh
cargo run -p rediv-ui --example showcase
```

prints the theme variables, a page worth of components rendered to
HTML, and the state logic (tabs keyboard, pagination, modal, toast
expiry) driven natively.

## Honest limits

- **This is a component core, not a full design system.** No date
  picker, combobox/autocomplete, data table, menu, drawer, or
  virtualized list. Card/modal bodies are text; richer content is
  yours to compose around the specs (or via `web::node` on a spec you
  built yourself).
- **The wasm `web` module is compile-checked, not browser-tested.**
  `cargo check -p rediv-ui --target wasm32-unknown-unknown` passes and
  the module converts the exact specs the native tests verify, but no
  automated test runs it in a real browser. Treat browser behavior as
  unverified until exercised in an app.
- **No focus management.** The modal renders `role="dialog"` +
  `aria-modal` and wires backdrop/close clicks, but does not trap
  focus, return focus on close, or listen for Escape itself — drive
  `ModalState::handle_key` from your own key handler. Tabs expose
  `TabsState::handle_key` the same way; the `web` module only wires
  clicks.
- **Checkbox indeterminate is ARIA-only.** It renders
  `aria-checked="mixed"` + `data-indeterminate`, but the DOM
  `indeterminate` property (which draws the dash) can only be set
  from script and the bridge does not set it.
- **Tooltip positioning is CSS-hover or manual geometry.**
  `Tooltip::wrap` gives hover/focus-within display with fixed
  placement classes; `place_tooltip` computes flip/clamp coordinates
  from measurements you supply. There is no scroll/resize tracking,
  delay, or portal — tooltips inside `overflow: hidden` ancestors
  will clip.
- **Toast expiry needs your tick.** The queue never reads a clock;
  call `ToastQueue::expire(now_ms)` from a timer and re-render.
- **Avatar fallback colors** come from a fixed 8-color palette hashed
  from the name — stable, but not theme-aware.

## License

MIT OR Apache-2.0, like the rest of Rediv.
