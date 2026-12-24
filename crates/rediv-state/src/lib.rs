//! Reactive state for Rediv, in pure Rust with no dependencies.
//!
//! Rediv's runtime has local hook state (`use_state`), a plain shared
//! `Signal`/`Store` with no notifications, and a one-shot `Memo`. This
//! crate adds the missing reactive layer for state that lives outside a
//! single component:
//!
//! - [`Atom`] — a cloneable handle to one value, with subscribers,
//!   equality suppression and batched notifications ([`batch`]).
//! - [`Derived`] — a read-only value computed from one or two atoms,
//!   recomputed only when a source actually changes.
//! - [`Store`] — reducer/dispatch state with selector subscriptions
//!   (notify only when the selected slice changes) and veto middleware.
//! - Persistence — a string [`Storage`] trait with [`MemoryStorage`],
//!   save/load/persist helpers using your own (de)serialize closures.
//! - [`History`] — undo/redo wrapper with a bounded past stack.
//!
//! On wasm32 with the default `rediv` feature, the bridge mirrors atoms
//! into a component's hook `State` (`bind_atom_to_state`, `use_atom`,
//! `use_derived`, `bind_selector_to_state`) so changes re-render, and
//! persists to browser localStorage/sessionStorage.
//!
//! Everything is single-threaded (`Rc`-based, like the Rediv runtime):
//! handles are neither `Send` nor `Sync`, and values must be `'static`
//! and are expected to be [`Clone`] (wrap large values in an `Rc`).
//!
//! ```rust
//! use rediv_state::{batch, Atom, Derived};
//! use std::cell::RefCell;
//! use std::rc::Rc;
//!
//! let first = Atom::new("Ada".to_string());
//! let last = Atom::new("Lovelace".to_string());
//! let full = Derived::combine(&first, &last, |first, last| format!("{first} {last}"));
//!
//! let seen = Rc::new(RefCell::new(Vec::new()));
//! let seen_in_sub = seen.clone();
//! let _sub = full.subscribe(move |name| seen_in_sub.borrow_mut().push(name.clone()));
//!
//! // One batched transaction: one recompute, one notification.
//! batch(|| {
//!     first.set("Grace".to_string());
//!     last.set("Hopper".to_string());
//! });
//! assert_eq!(full.get(), "Grace Hopper");
//! assert_eq!(*seen.borrow(), vec!["Grace Hopper".to_string()]);
//! ```

pub mod atom;
pub mod batch;
pub mod derived;
pub mod history;
pub mod persistence;
pub mod store;
pub mod subscription;

pub use atom::Atom;
pub use batch::batch;
pub use derived::Derived;
pub use history::{DEFAULT_HISTORY_LIMIT, History};
pub use persistence::{
    MemoryStorage, Storage, StorageError, load_atom, load_store, persist_atom,
    persist_atom_with_error_handler, persist_store, persist_store_with_error_handler, save_atom,
    save_store,
};
pub use store::Store;
pub use subscription::Subscription;

#[cfg(all(feature = "rediv", target_arch = "wasm32"))]
mod bridge;

#[cfg(all(feature = "rediv", target_arch = "wasm32"))]
pub use bridge::{
    LocalStorage, SessionStorage, bind_atom_to_state, bind_derived_to_state,
    bind_selector_to_state, persist_atom_to_local_storage, persist_store_to_local_storage,
    use_atom, use_atom_value, use_derived, use_selector,
};
