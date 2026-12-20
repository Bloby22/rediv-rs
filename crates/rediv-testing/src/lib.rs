//! Testing utilities for Rediv, in pure Rust with no dependencies.
//!
//! Rediv's runtime only exists on wasm32, which makes component logic
//! awkward to test: no `cargo test` on your machine, no fast feedback.
//! This crate mirrors the runtime's virtual tree with a native type
//! ([`VNode`], same builder shape) and adds the testing layer around
//! it, in the Testing Library spirit:
//!
//! - **Render harness** — [`render`] mounts a component closure,
//!   re-renders after every user event; [`render_tree`] mounts a
//!   static tree and mutates it in place.
//! - **Queries** — `get_by_role` (implicit ARIA roles + accessible
//!   name), `get_by_label_text`, `get_by_text`, `get_by_placeholder`,
//!   `get_by_test_id`, plus tag/class/id/attr. `query_by_*` returns
//!   `Option`, `get_all_by_*` returns everything, and failures panic
//!   with the pretty-printed tree.
//! - **User events** — `click` (respects `disabled`, toggles
//!   checkboxes, submits forms, forwards label clicks), `type_text`
//!   (per-character key/input events), `change`, `key_down`, `submit`,
//!   and a fired-handler log for named handlers.
//! - **Matchers** — [`expect`] with `to_have_text_content`,
//!   `to_have_class`, `to_be_disabled`, `to_be_visible`,
//!   `to_have_value`, …, each with a `check_*` `Result` form and
//!   `.not()` negation.
//! - **Snapshots** — deterministic [`pretty`] printing, inline
//!   [`assert_snapshot`] with line diffs, and file snapshots with
//!   `REDIV_UPDATE_SNAPSHOTS=1` update mode.
//! - **Fake timers** — [`FakeTimers`]: manually advanced clock,
//!   `set_timeout`/`set_interval`, `run_pending`/`run_all` with a
//!   loop guard. No sleeping, fully deterministic.
//! - **Mocks** — [`MockFn`]: recording closure with stub/sequence
//!   return values and call assertions.
//!
//! On wasm32 with the default `rediv` feature, `from_runtime_node`
//! and `render_rediv` convert real runtime `Node`s into `VNode`s for
//! querying and snapshotting.
//!
//! ```rust
//! use rediv_testing::{contains, el, expect, render};
//! use std::cell::RefCell;
//! use std::rc::Rc;
//!
//! let name = Rc::new(RefCell::new(String::new()));
//! let in_component = name.clone();
//! let mut screen = render(move || {
//!     let name = in_component.clone();
//!     let setter = name.clone();
//!     el("form")
//!         .child(el("label").attr("for", "name").child("Name").build())
//!         .child(
//!             el("input")
//!                 .id("name")
//!                 .value(name.borrow().clone())
//!                 .on("input", move |event| {
//!                     *setter.borrow_mut() = event.value.clone().unwrap_or_default();
//!                 })
//!                 .build(),
//!         )
//!         .child(el("p").child(format!("Hello, {}!", name.borrow())).build())
//!         .build()
//! });
//!
//! let input = screen.get_by_label_text("Name");
//! screen.type_text(&input, "Ada");
//! expect(&screen.get_by_text(contains("Hello"))).to_have_text_content("Hello, Ada!");
//! ```
//!
//! # Honest scope
//!
//! This tests **virtual trees and component logic natively** — it is
//! not a browser. There is no DOM, no layout, no CSS cascade, no real
//! focus or event bubbling (handlers fire only on the target element,
//! plus the documented form/label/checkbox behaviours), and
//! visibility is a tree check (`hidden`/`display: none`/…), not
//! geometry. Accessible-name and implicit-role computation cover the
//! common cases, not the full ARIA spec. Handlers converted from
//! runtime nodes on wasm32 are recording stubs, because the real
//! closures expect a browser event. For end-to-end truth, run the
//! app in a browser; for fast logic tests, this is the tool.
//!
//! Everything is single-threaded (`Rc`-based, like the Rediv
//! runtime): handles are neither `Send` nor `Sync`.

pub mod harness;
pub mod matchers;
pub mod mock;
pub mod query;
pub mod snapshot;
pub mod timers;
pub mod vnode;

pub use harness::{EventError, FiredEvent, Screen, render, render_tree};
pub use matchers::{Expect, expect};
pub use mock::{MockFn, spy};
pub use query::{
    Element, QueryError, RoleQuery, TextMatch, accessible_name, contains, contains_ignore_case,
    effective_role, exact, exact_ignore_case, implicit_role,
};
pub use snapshot::{
    assert_snapshot, assert_snapshot_file, check_snapshot, check_snapshot_file, line_diff, pretty,
    pretty_element, snapshot_dir, update_snapshots_enabled,
};
pub use timers::{DEFAULT_LOOP_GUARD, FakeTimers, TimerError, TimerId};
pub use vnode::{
    El, Event, Handler, HandlerCallback, IntoVNode, VElement, VNode, el, fragment, normalize_space,
    text,
};

#[cfg(all(feature = "rediv", target_arch = "wasm32"))]
mod bridge;

#[cfg(all(feature = "rediv", target_arch = "wasm32"))]
pub use bridge::{from_runtime_node, render_rediv};
