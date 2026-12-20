# rediv-router

Client-side routing for [Rediv](../../README.md), in pure Rust — no
JavaScript router, no build step.

Two halves, usable together or apart:

- **The core** — route patterns, matching, guards, redirects, URL
  building and an in-memory history. No dependencies, works on every
  target, fully testable natively.
- **The browser half** (wasm32, default `rediv` feature) — a `link`
  component returning a Rediv `Node`, browser history helpers and
  popstate listening.

```rust
use rediv_router::{GuardDecision, Router};

#[derive(Debug, PartialEq)]
enum Page { Home, User, Admin, Login, NotFound }

let mut router = Router::new();
router.route("/", Page::Home)?;
router.route("/users/:id", Page::User)?;
router.route("/login", Page::Login)?;
router
    .route("/admin", Page::Admin)?
    .guard(|_| GuardDecision::redirect("/login"));
router.route("/*rest", Page::NotFound)?;

let matched = router.match_path("/users/42?tab=posts").unwrap();
assert_eq!(matched.value, &Page::User);
assert_eq!(matched.param("id"), Some("42"));
assert_eq!(matched.query().get("tab"), Some("posts"));

// Guards and redirects resolve together:
let resolution = router.resolve("/admin");
assert_eq!(resolution.matched().unwrap().value, &Page::Login);
```

## Patterns

| Pattern        | Matches                                              |
| -------------- | ---------------------------------------------------- |
| `/users/new`   | exactly that path                                    |
| `/users/:id`   | one segment, captured as `id`                        |
| `/files/*rest` | the rest of the path (possibly empty), as `rest`     |
| `/files/*`     | the rest of the path, captured under `"*"`           |
| `/`            | the root                                             |

The leading slash is optional and a trailing slash is ignored.
Segments are percent-decoded after splitting, so `/users/a%2Fb`
captures `id == "a/b"` and never splits into two segments. Query
strings keep repeated keys (`?tag=a&tag=b`), `+` means space in the
query but a literal plus in the path, and fragments are parsed and
decoded.

Matching is by **specificity, not registration order**: at the first
segment where two matching patterns differ in kind, static beats
`:param` beats `*wildcard`, and an exact end beats a wildcard.
`/users/new` wins over `/users/:id` whichever was registered first.
Registration order only breaks exact ties.

Nested routes share a prefix and its captures:

```rust
let mut orgs = RouteGroup::new("/orgs/:org")?;
orgs.route("/members/:id", Page::Member)?; // captures org and id
router.mount(orgs);
```

`Router::nest(prefix, other_router)` mounts a whole router the same
way. Prefixes must not contain a wildcard.

## Guards and redirects

A guard returns `Allow`, `Redirect(target)` or `Block { reason }`.
Guards attach per route (`.guard(...)` after `route(...)`), per group,
or globally with `before_each`; global guards run first, and the
first non-`Allow` decision wins. Guards only run when a route
matched.

`resolve` follows redirects — absolute, relative to the current
parent, or query-only — until a route matches, a guard blocks,
nothing matches, or the chain loops / exceeds the redirect limit
(default 10, `set_max_redirects`). The result carries the redirect
chain either way. `resolve_once` stops at the first redirect for
callers that want to push it onto history themselves.

## URL building

```rust
let url = build_url("/users/:id", [("id", "a/b c")], &query, Some("top"))?;
// "/users/a%2Fb%20c?..." — values are percent-encoded per segment;
// a wildcard value keeps its "/" separators.
```

## History and active links

`MemoryHistory` is the testable counterpart of the browser history:
`push` / `replace` / `back` / `forward` / `go`, entries and index,
and listeners whose `Subscription` handle unregisters on drop.
Clones share one stack.

`is_active(current, target, ActiveMatch::Exact | Prefix)` decides
whether a link is the current page: prefix matching is
segment-boundary aware (`/users` is active on `/users/42`, not on
`/users2`), and the root link is exact-only so it is not always lit.

## Browser half (wasm32)

```rust
use rediv_router::{link, nav_link, on_popstate};
use rediv::prelude::*;

let node = nav_link("/users", text("Users")); // gets class "active" when current
let plain = link("/about", text("About"));

let listener = on_popstate(|location| {
    // re-render for location.path / location.query / location.fragment
})?;
// keep `listener` alive; dropping it unregisters
```

`link` renders an `<a href>` and intercepts plain left-clicks
(`preventDefault`, then pushState through the Rediv runtime).
Middle/right clicks, Ctrl/Cmd/Shift/Alt clicks, already-prevented
events, external targets (another origin, `mailto:`, …),
fragment-only hrefs, non-`_self` `target`s and `download` links are
left to the browser. An absolute URL on the same origin navigates
internally to its path. `link_with` / `nav_link_with` take
`LinkOptions` (class, active class and matching mode, target, rel,
replace-instead-of-push, extra attributes); `target="_blank"` gets
`rel="noopener noreferrer"` unless a rel is set.

`navigate` / `replace` push or replace a history entry and dispatch
a synthetic `popstate`, because the browser does not fire one for
pushState — that is what makes `on_popstate` listeners re-render.
`back` / `forward` use the real browser history, and
`current_location()` parses `pathname + search + hash`.

## What this is not

An honest subset — a router core, not a framework:

- No reactive location signal or hook: keep the current `Location`
  in your own state, updated from `on_popstate`.
- No scroll restoration, no focus management, no data loading, no
  route-level code splitting, no named routes.
- No optional segments (`/users/:id?`), regex parameters or
  mid-pattern wildcards; a wildcard is last or it is an error.
- The browser half talks to `window` through `js_sys::Reflect`
  because the Rediv runtime only exposes pushState navigation; it
  adds wasm-only `wasm-bindgen` / `js-sys` dependencies (already in
  the workspace lockfile). With `default-features = false` the core
  has no dependencies at all.
- Parsing is forgiving like an address bar: invalid percent sequences
  stay literal and invalid UTF-8 decodes lossily instead of failing
  navigation.

## Example

```sh
cargo run -p rediv-router --example router
```

walks through matching, guards, redirects, URL building, memory
history and active links natively.

## License

MIT OR Apache-2.0, like the rest of Rediv.
