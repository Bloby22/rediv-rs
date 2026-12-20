//! Client-side routing for Rediv, in pure Rust.
//!
//! Two halves, usable together or apart:
//!
//! - **The core** — [`Router`] with static / `:param` / `*wildcard`
//!   patterns matched by specificity (static beats parameter beats
//!   wildcard, whatever the registration order), percent-decoding,
//!   query strings with repeated keys, fragments, nested route groups,
//!   guards that allow, redirect or block, redirect resolution with a
//!   loop limit, URL building, an in-memory [`MemoryHistory`] with
//!   listeners, and active-link matching. No dependencies, every
//!   target, fully testable natively.
//! - **The browser half** (wasm32, default `rediv` feature) — a
//!   `link` component returning a Rediv `Node`, `navigate` /
//!   `replace` / `back` / `forward`, `current_location`, and
//!   `on_popstate` with an unregistering handle.
//!
//! ```
//! use rediv_router::{GuardDecision, Router};
//!
//! #[derive(Debug, PartialEq)]
//! enum Page { Home, User, Admin, Login, NotFound }
//!
//! let mut router = Router::new();
//! router.route("/", Page::Home).unwrap();
//! router.route("/users/:id", Page::User).unwrap();
//! router.route("/login", Page::Login).unwrap();
//! router
//!     .route("/admin", Page::Admin)
//!     .unwrap()
//!     .guard(|_| GuardDecision::redirect("/login"));
//! router.route("/*rest", Page::NotFound).unwrap();
//!
//! let matched = router.match_path("/users/42?tab=posts").unwrap();
//! assert_eq!(matched.value, &Page::User);
//! assert_eq!(matched.param("id"), Some("42"));
//! assert_eq!(matched.query().get("tab"), Some("posts"));
//!
//! // Guards and redirects resolve together:
//! let resolution = router.resolve("/admin");
//! assert_eq!(resolution.matched().unwrap().value, &Page::Login);
//! assert_eq!(resolution.redirects(), ["/login"]);
//! ```
//!
//! This is a router core, not a framework: there is no reactive
//! location signal, no scroll restoration, no data loading and no
//! named routes. On wasm, subscribe with `on_popstate` and keep the
//! current [`Location`] in your own state. See the crate README for
//! the full subset notes.

pub mod active;
pub mod history;
pub mod pattern;
pub mod router;
pub mod url;

pub use active::{ActiveMatch, is_active, is_pattern_active};
pub use history::{HistoryAction, HistoryEvent, MemoryHistory, Subscription};
pub use pattern::{BuildError, BuildUrlError, Pattern, PatternError, Segment, build_url};
pub use router::{
    Guard, GuardContext, GuardDecision, Matched, OnceResolution, Resolution, Route, RouteGroup,
    Router, guard_fn,
};
pub use url::{
    Location, Pairs, Params, Query, is_external_url, percent_decode, percent_decode_query,
    percent_encode,
};

#[cfg(all(feature = "rediv", target_arch = "wasm32"))]
pub mod web;

#[cfg(all(feature = "rediv", target_arch = "wasm32"))]
pub use web::{
    LinkOptions, PopStateListener, back, current_location, forward, link, link_with, nav_link,
    nav_link_with, navigate, on_popstate, replace,
};
