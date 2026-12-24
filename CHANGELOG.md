# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
While the version is below 1.0.0, minor releases may contain breaking API
changes; anything breaking is called out under **Changed** or **Removed**
so it can be spotted at a glance.

## [Unreleased]

### Added

- The `.rsx` compiler (`rediv::compiler::parser::transpile`): elements,
  attributes, events, spread, `#[component]` props, fragments, `if`, `for`,
  `match`, `<style>`, `<style scoped>` and `<script>`, with errors at line and column.
- `rediv::compiler::build::rsx()` and `include_rsx!` compile a crate's
  templates from `build.rs`, so `rediv build` and `rediv dev` handle `.rsx`.
- `rediv init` now creates a runnable browser app.
- `<script>` is recognised in `.rsx` as a raw-text element: the
  JavaScript body is never parsed as markup or Rust (`<` and braces
  stay untouched), the AST carries it as `Node::Script`, the runtime
  renders it via `script_node(...)` as text content, and the VS Code
  extension highlights the body as JavaScript and no longer reports
  tag-looking strings inside it. External files keep working through
  `el("script").attr("src", url)`.
- Runtime: `El` implements `IntoNode`, so `.child(el("br"))` works without
  `.build()`.
- Runtime: `use_effect_with` (dependencies and cleanup) and `use_memo`.
- Runtime: `Signal` and `Store` re-render the components that read them.
- State: `use_atom_value` and `use_selector` hooks.
- Runtime: `hydrate_component`, and `hydrate` now adopts the existing HTML
  instead of appending a second copy.
- Sass: `str-slice`, `str-insert` and `str-index`.
- A CI workflow; the `just`, `task` and pre-commit checks now cover the
  whole workspace, including a `wasm32` build of the full SDK.

### Fixed

- Live server: a reload or error event sent right after a browser connected,
  or a file edited right after the server started, is no longer lost.
- Runtime: `use_ref` keeps its value across re-renders instead of creating a
  new one each time.

- Runtime: `mount_component` now updates only the DOM nodes that changed
  instead of rebuilding the whole root, so focus and typed values survive a
  re-render, and keyed list items are moved rather than recreated.
- Runtime: listeners and node refs of nested elements are released with
  their element; nested listeners no longer accumulate on each render.

- Router: a `://` inside a path or query (`/login?next=https://…`) no
  longer makes `Location::parse` discard the real path and query.
- Sass: runaway mixin or function recursion returns an error instead of
  overflowing the stack. Nesting is limited to 64 calls.
- Sass: absurdly deep nesting returns an error instead of crashing.
- Sass: nested parentheses are parsed once instead of taking exponential
  time.
- UI: `pagination_range` no longer overflows on very large page numbers.
- Testing and devtools: both build for `wasm32` again; their runtime
  bridges now handle `Node::Script`.
- PostCSS: minifying no longer rewrites the inside of strings or `url()`,
  strips units inside `calc()`/`min()`/`max()`/`clamp()` or custom
  properties, or removes the space after `)`.
- Fetch: the retry delay no longer collapses for huge attempt numbers.
- SDK: tests, doc tests and the example build with non-default feature
  sets.

### Removed

- `runtime::diff::{diff, Change}` and `runtime::patch::apply`, which could
  only replace the whole root.

### Changed

- `use_future` spawns only on the first render, not on every one, and
  `use_ref` requires `T: 'static`.

- `util::slugify` transliterates accented Latin letters to ASCII
  (`"Krásná neděle"` now gives `"krasna-nedele"`, previously
  `"kr-sn-ned-le"`). Slugs stored or linked from earlier output differ.

## [0.3.0] - 2026-12-21

### Added

- The full Rediv SDK is versioned together at 0.3.0: the runtime, CLI and
  every workspace crate (`rediv-sdk`, UI, router, state, forms, fetch,
  icons, Tailwind, PostCSS, Sass, animation, testing and devtools).
- VJ Scut portfolio example under `examples/vj-scut`, built with the SDK
  crates, Lucide icons and generated Tailwind/animation CSS.
- VS Code extension 0.3.2: `Vec<Element>` generics and `->` return types
  are no longer reported as unclosed tags, with regression tests.

- `rediv build [path]` is now a complete bundle command: release by
  default with `--debug`, `--out-dir`/`-o`, `--package`, `--features`,
  `--wasm-opt` and `--no-clean`; the exact Cargo `.wasm` artifact is
  read from Cargo's JSON messages (workspaces and `CARGO_TARGET_DIR`
  work, dependency cdylibs are not mistaken for the app), output goes
  to `dist/pkg/` with the project `index.html` shell preserved and
  pointed at the bundle, `public/` assets are copied, and the result
  is staged so a failed build keeps the previous `dist/`. The command
  reports output files and sizes, refuses output directories that
  would replace sources, and `out_dir` can be set in `rediv.toml`.
  This also fixes the generated `index.html`, which previously loaded
  a `/main.js` the build never produced. `rediv dev` rebuilds now use
  the debug profile.

- CLI commands and live server: `rediv serve [directory]` (live server
  without a build, reloads on file change), `rediv preview [directory]`
  (serve a finished build as-is, `--watch` adds reload), `rediv help
  [command]` and `rediv version`, plus `new`/`start` aliases for
  `init`/`dev`. Server commands take `--host`, `--port`/`-p`, `--open`
  and `--no-reload` (`dev` also `--no-build`); host/port defaults can be
  set in `rediv.toml`. `rediv dev` now watches project sources, rebuilds
  on change and live-reloads the browser through an injected client and
  a server-sent-events stream (`/__rediv/livereload`); a failed rebuild
  shows an error overlay instead of reloading. The server is
  multi-threaded, refuses path traversal, returns real 404s for missing
  assets while keeping SPA fallback for extensionless routes, and sends
  `Cache-Control: no-store`.

- Portfolio example under `examples/portfolio`, built with the Rediv SDK.

### Added

- New workspace crate `crates/rediv-sdk` (0.1.0): the Rediv SDK. One
  dependency re-exports the runtime and every library crate behind
  feature flags — `app` preset by default (core, ui, router, state,
  form, fetch, icons, tailwind, animation), `full` adds postcss, sass,
  testing and devtools, or pick individual features for a minimal
  tree. Includes a namespaced prelude, a machine-readable module
  catalogue (`modules()` / `has_module()`), an `sdk_tour` example and
  the SDK guide in `docs/SDK.md`.

- New `rediv::util` module with small pure helpers that work on every
  target: `classes` for conditional class names, `slugify` for URL
  slugs, `escape_html` for safe interpolation into markup,
  `truncate_chars` for shortening text by characters, `pluralize`
  for singular/plural labels and `clamp` for keeping a number inside
  a range. All six are re-exported from the prelude.

- New workspace crate `crates/lucide-rediv`: Lucide SVG icons as static
  shape data, renderable as a Rediv component on wasm32
  (`icon(CHECK, IconProps::new().size(16))`) or as a plain SVG string on
  any target, with size, stroke width, colour, class and accessible-title
  props, name lookup with aliases, and ISC attribution for the icon shapes.
  Version 0.2.0 ships the complete official Lucide set — all 2,199 icons
  from lucide-static 1.94.0, generated into per-letter modules with no
  custom SVG — and extends `Shape` with ellipses, filled circles and
  separate rect corner radii. The earlier category modules remain as
  re-exports.
- New workspace crate `crates/rediv-tailwind` (0.1.0): Tailwind-style
  utility classes in pure Rust. `Classes`/`cx!` build class strings with
  tailwind-merge-style conflict resolution; `generate` turns used classes
  into a stylesheet with the Tailwind v4 palette, spacing and breakpoints,
  stacked variants, opacity modifiers and arbitrary values, reporting
  unknown classes instead of dropping them. On wasm32, `install` injects
  the generated CSS through the Rediv runtime.
- New workspace crate `crates/rediv-postcss` (0.1.0): PostCSS-style CSS
  processing in pure Rust. A structural parser and plugin pipeline with
  built-in nesting, custom media, custom properties, autoprefixer,
  `@import` inlining and minify plugins, a `Processor::preset()` wiring
  up the common transforms, closure plugins via `plugin_fn`, and runtime
  injection through the Rediv runtime on wasm32.
- New workspace crate `crates/rediv-sass` (0.1.0): a Sass (SCSS)
  compiler in pure Rust — variables with `!default`/`!global`, nesting
  with `&`, mixins with `@content`, functions, `@if`/`@for`/`@each`/
  `@while`, `@use` modules with namespaces and `with (…)` configuration,
  `@import` partials, `@extend` with placeholders, interpolation,
  unit arithmetic, lists/maps and the common built-in functions.
  Compressed output reuses the rediv-postcss minifier; on wasm32,
  `install` injects the compiled CSS through the Rediv runtime.

- New workspace crate `crates/rediv-router` (0.1.0): client-side routing
  in pure Rust — static/`:param`/`/*wildcard` patterns with specificity
  ordering, percent-decoding, query parsing, guards with redirects and
  loop limits, URL building, an in-memory history with listeners, and
  active-link matching. On wasm32, a `link` component, browser history
  helpers and popstate listening through the Rediv runtime.
- New workspace crate `crates/rediv-state` (0.1.0): reactive state in
  pure Rust — `Atom` with subscribers, unsubscribe handles, equality
  suppression and batched notifications; `Derived` values from one or
  two sources; a reducer `Store` with selector subscriptions and
  middleware; string persistence with a memory backend; and undo/redo
  history. On wasm32, bridges into Rediv hook state and local storage.
- New workspace crate `crates/rediv-form` (0.1.0): form state and
  validation in pure Rust — named fields with touched/dirty/error
  state, built-in and custom validators, cross-field rules, validate
  modes, submit/reset, field arrays, typed parsing helpers and
  urlencoded serialization/parsing. On wasm32, bound input, textarea,
  select and checkbox nodes with accessible error wiring.
- New workspace crate `crates/rediv-fetch` (0.1.0): fetch-style HTTP in
  pure Rust — request builder with query encoding, headers, bodies and
  auth helpers; its own JSON parser/serializer; retry policy with
  backoff, jitter and `Retry-After`; interceptors; a TTL response cache
  with stale-while-revalidate decisions; and a query state machine.
  Natively it runs over a `Transport` trait (mock included); on wasm32
  it executes through the browser `fetch` API with abort timeouts.

- New workspace crate `crates/rediv-ui` (0.1.0): UI components in pure
  Rust — light/dark theme tokens with generated CSS custom properties and
  a component stylesheet, buttons, badges, alerts, cards, avatars,
  progress, form controls with accessible hint/error wiring, breadcrumbs,
  tabs, accordions, pagination, tooltips, modals and a toast queue.
  Every component builds a plain element spec that renders to escaped
  HTML on any target; on wasm32 the same spec converts into a runtime
  node with event handlers wired.
- New workspace crate `crates/rediv-animation` (0.1.0): animation in
  pure Rust — the standard easing families plus a cubic-bezier solver and
  `steps()`, tweens with delay/repeat/yoyo over injected time, keyframes
  with per-segment easing and generated `@keyframes` CSS, spring physics
  with presets, parallel/sequential/staggered timelines, a
  play/pause/seek player, FLIP and transform helpers, colour
  interpolation and reduced-motion support. On wasm32 it injects
  generated CSS and drives frames through the runtime scheduler.
- New workspace crate `crates/rediv-testing` (0.1.0): Testing
  Library-style utilities for virtual trees in pure Rust — queries by
  role, label, text, placeholder and test id with accessible-name
  resolution, user events (click, typing, change, submit) over a
  re-rendering harness, matchers, deterministic snapshots with diffs,
  fake timers and recording mocks. On wasm32, runtime nodes convert into
  the same tree type; it tests tree logic natively, not a real browser.
- New workspace crate `crates/rediv-devtools` (0.1.0): in-app developer
  tools in pure Rust — a component-tree registry with duplicate/missing
  key warnings, a render profiler with budgets and slowest-component
  ranking, state snapshot history with diffs and time-travel inspection,
  a leveled event log, performance marks/measures, network request
  records, and text/JSON/HTML-overlay session reports, with a global
  session that no-ops when disabled. On wasm32 it inspects runtime
  nodes and renders an overlay node; it is instrumentation, not a
  browser extension.

### Added

- A CI workflow; the `just`, `task` and pre-commit checks now cover the
  whole workspace, including a `wasm32` build of the full SDK.

### Fixed

- `SourceMap::to_json` now escapes the source and generated paths as
  JSON. It previously used Rust debug formatting, which writes control
  characters as `\u{1}` — output no JSON parser accepts. Covered by
  the new `tests/sourcemap.rs`, which also tests `SourceMap::lookup`
  (exact hit, nearest-previous fallback, and the before-first-entry
  and empty-map cases).

## [0.2.0] - 2026-12-20

### Added

- Expanded root documentation: a full README with quick start, feature-flag
  and CLI tables, runtime overview, project-status map and troubleshooting;
  a detailed contributing guide; and fuller security and code-of-conduct
  policies.
- Further expanded root documentation with an `.rsx` syntax guide, builder
  API walkthrough, state/hooks/forms/routing notes, project configuration
  and generated-output tables, accessibility, application security,
  performance expectations, roadmap and non-goals, stability policy and a
  FAQ in the README; area checklists, design-proposal guidance and
  copy-paste templates in CONTRIBUTING; a threat model, report template,
  disclosure process and hardening guidance in SECURITY; and practical
  examples, maintainer responsibilities and appeals in the code of
  conduct.
- Subfolder organisation where folders had grown crowded: the runtime is
  split into `render/` and `core/` (alongside `state/`, `hooks/`, `events/`,
  `forms/` and `router/`), the compiler gained a `frontend/` folder, and
  public module paths are preserved through re-exports.
- Root project files that were missing from the repository: `Cargo.toml`
  and `Cargo.lock`, `.editorconfig`, `.gitignore`, `rust-toolchain.toml`,
  dual MIT/Apache-2.0 licenses, and the `benches/`, `editors/`, `examples/`
  and `templates/` trees.
- VS Code extension 0.3.0: expanded IntelliSense (112 HTML tags, workspace components, attribute values, hover, signature help, go-to-definition, diagnostics with quick fix) and richer `.rsx` syntax highlighting.
- CLI module sources under `src/cli/` (`commands/`, `pipeline/`, `server/`)
  and the counter example and VS Code extension sources.

### Changed

- Root documentation now describes the implementation as it is: the
  general `.rsx` compiler (lexer, parser, analysis, code generation) and
  CLI transpilation are not finished, the counter example uses an
  example-local transpiler, the mounted runtime rebuilds its root instead
  of patching, and the integration-test and benchmark files are empty
  entry points. Earlier wording overstated each of these.
- Repository URL in `Cargo.toml` now points at
  `https://github.com/rediv-rs/rediv-rs`.
- The counter example and editor READMEs document build, serve and
  troubleshooting steps instead of assuming prior knowledge.

### Removed

- Placeholder files that contained no implementation or documentation,
  including empty template, script and fixture files and empty root config
  files. The repository now contains only files with real content; planned
  work is tracked in issues rather than stub files.

### Added

- A CI workflow; the `just`, `task` and pre-commit checks now cover the
  whole workspace, including a `wasm32` build of the full SDK.

### Fixed

- Clippy warning in the compiler (`map_or` simplified to `is_some_and`) and
  formatting across the crate (`cargo fmt`).

## [0.1.0]

### Added

- Initial development release.
- `.rsx` compiler foundations: AST, spans, diagnostics, source-map types
  and HTML-rule tables. The lexer, parser, most analysis passes and code
  generation are not implemented yet.
- Browser runtime for WebAssembly: element builder, full-root rendering,
  state hook, signals, store, effects, events, form binding helpers and
  router foundations. Diff/patch rendering and hydration are incomplete.
- `rediv` command-line tool with `init`, `dev`, `build`, `check`, `fmt`,
  `clean`, `doctor` and `tauri` commands; RSX transpilation and live
  reload are not wired up yet.
- Tauri integration and native desktop modules.
- Counter example under `examples/counter` demonstrating state and events.
- VS Code extension sources under `editors/vscode` with syntax highlighting,
  snippets and completions for `.rsx` files.
- Reserved integration-test and benchmark entry points under `tests/` and
  `benches/`; they do not contain cases yet. Unit tests cover CLI argument
  parsing and `rediv.toml` config loading.

## Adding an entry

When you make a user-visible change, add a line under **[Unreleased]** in
the matching category:

- **Added** — new features, commands, syntax or documentation.
- **Changed** — behaviour changes in existing functionality, including
  breaking changes before 1.0.0.
- **Deprecated** — functionality that still works but is on its way out.
- **Removed** — deleted features, syntax or files.
- **Fixed** — bug fixes.
- **Security** — vulnerability fixes (see [SECURITY.md](SECURITY.md)).

Write entries for users of the project, not as a copy of the commit log:
say what changed for them and, for breaking changes, what they need to do
differently. Purely internal refactors with no visible effect do not need
an entry.

## Versioning and migration notes

- While the version is below 1.0.0, a minor release (`0.2.0`, `0.3.0`, …)
  may contain breaking changes to the `.rsx` syntax, the runtime API, CLI
  commands and generated code. Patch releases (`0.1.1`, …) are for fixes
  that do not intentionally break those surfaces.
- Every breaking change gets a **Changed** or **Removed** entry that says
  what a user must do differently, with before/after examples when syntax
  or an API signature moves. If you find a breaking change without such an
  entry, that is a documentation bug — please report it.
- Security fixes are listed under **Security** with the affected versions
  and the version to upgrade to, following [SECURITY.md](SECURITY.md).
- Deprecations are announced under **Deprecated** at least one minor
  release before removal whenever practical, with the replacement named.

## Release checklist

For the maintainer cutting a release:

1. Move the **[Unreleased]** entries under a new version heading with the
   release date, and update the comparison links at the bottom of this
   file.
2. Bump `version` in `Cargo.toml` and make sure the README status section
   and feature tables still match the code being released.
3. Run the full check suite from [CONTRIBUTING.md](CONTRIBUTING.md),
   including the WASM target check and the counter example in a browser.
4. Tag the release, publish the GitHub release with these notes, and state
   plainly what is still incomplete — especially compiler, patching and
   test coverage — so the release page does not overclaim.

[Unreleased]: https://github.com/rediv-rs/rediv-rs/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/rediv-rs/rediv-rs/releases/tag/v0.3.0
[0.2.0]: https://github.com/rediv-rs/rediv-rs/releases/tag/v0.2.0
[0.1.0]: https://github.com/rediv-rs/rediv-rs/releases/tag/v0.1.0
