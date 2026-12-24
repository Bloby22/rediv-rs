//! Rediv runtime integration (wasm32 + `rediv` feature).
//!
//! Atoms and stores live outside components; a component renders from
//! Rediv's hook [`State`]. The bridge mirrors an atom into a `State`, so
//! writing the atom schedules a re-render of the bound component.
//! The mirror is one-way: write the atom, read the `State` in render.
//! (Rediv's `State` has no subscription API, so changes made directly
//! through `State::set` cannot flow back into an atom.)

use std::cell::RefCell;
use std::rc::Rc;

use rediv::runtime::State;

use crate::atom::Atom;
use crate::derived::Derived;
use crate::persistence::{
    Storage, StorageError, load_atom, load_store, persist_atom, persist_store,
};
use crate::store::Store;
use crate::subscription::Subscription;

/// Mirror `atom` into a component's hook `state`: syncs the current value
/// immediately, then every atom change sets the state, scheduling a
/// re-render. Keep the returned handle alive for as long as the binding
/// should last (dropping it unbinds).
///
/// Equal values are not mirrored again, so binding cannot cause a
/// re-render loop.
///
/// ```rust,ignore
/// fn counter() -> Node {
///     let state = use_state(|| COUNT.get());
///     // Bind once, e.g. in an effect guarded by your own flag, or use
///     // `use_atom` which manages the handle in a hook slot.
///     let _binding = bind_atom_to_state(&COUNT, &state);
///     el("span").text(state.get().to_string())
/// }
/// ```
pub fn bind_atom_to_state<T: Clone + PartialEq + 'static>(
    atom: &Atom<T>,
    state: &State<T>,
) -> Subscription {
    let last_mirrored = Rc::new(RefCell::new(atom.get()));
    if state.get() != *last_mirrored.borrow() {
        state.set(last_mirrored.borrow().clone());
    }
    let state = state.clone();
    atom.subscribe(move |value| {
        if *last_mirrored.borrow() != *value {
            *last_mirrored.borrow_mut() = value.clone();
            state.set(value.clone());
        }
    })
}

/// Mirror a [`Derived`] value into a component's hook `state`.
/// See [`bind_atom_to_state`].
pub fn bind_derived_to_state<T: Clone + PartialEq + 'static>(
    derived: &Derived<T>,
    state: &State<T>,
) -> Subscription {
    let last_mirrored = Rc::new(RefCell::new(derived.get()));
    if state.get() != *last_mirrored.borrow() {
        state.set(last_mirrored.borrow().clone());
    }
    let state = state.clone();
    derived.subscribe(move |value| {
        if *last_mirrored.borrow() != *value {
            *last_mirrored.borrow_mut() = value.clone();
            state.set(value.clone());
        }
    })
}

/// Mirror a selected slice of a [`Store`]'s state into a hook `state`.
/// The component re-renders only when the selected value changes.
pub fn bind_selector_to_state<S, A, T, Sel>(
    store: &Store<S, A>,
    selector: Sel,
    state: &State<T>,
) -> Subscription
where
    S: Clone + 'static,
    A: 'static,
    T: Clone + PartialEq + 'static,
    Sel: Fn(&S) -> T + 'static,
{
    let current = store.with_state(|state| selector(state));
    if state.get() != current {
        state.set(current);
    }
    let state = state.clone();
    store.select(selector, move |selected| {
        state.set(selected.clone());
    })
}

/// Hook form of [`bind_atom_to_state`]: call inside a component render
/// (under `mount_component`) and read the returned `State` as usual.
/// The binding handle is kept in a second hook slot, so this consumes
/// two hook slots and must be called unconditionally, in the same order,
/// on every render — like every Rediv hook.
///
/// Caveats, honestly: the first atom passed wins — passing a different
/// atom on a later render does not rebind. Outside a component render
/// there is no hook slot to keep the binding in, so the subscription is
/// dropped immediately and the returned state never updates; use
/// [`bind_atom_to_state`] there instead.
pub fn use_atom<T: Clone + PartialEq + 'static>(atom: &Atom<T>) -> State<T> {
    let state = rediv::runtime::use_state(|| atom.get());
    // A slot holding the binding handle. `State::get` clones the `Rc`
    // without scheduling a re-render (unlike `State::update`), so
    // checking the slot on every render is free of render loops.
    let slot = rediv::runtime::use_state(|| Rc::new(RefCell::new(None::<Subscription>)));
    let slot = slot.get();
    if slot.borrow().is_none() {
        let binding = bind_atom_to_state(atom, &state);
        *slot.borrow_mut() = Some(binding);
    }
    state
}

/// Hook form of [`bind_derived_to_state`]. Same slot rules and caveats
/// as [`use_atom`]: two hook slots, first derived value wins.
pub fn use_derived<T: Clone + PartialEq + 'static>(derived: &Derived<T>) -> State<T> {
    let state = rediv::runtime::use_state(|| derived.get());
    let slot = rediv::runtime::use_state(|| Rc::new(RefCell::new(None::<Subscription>)));
    let slot = slot.get();
    if slot.borrow().is_none() {
        let binding = bind_derived_to_state(derived, &state);
        *slot.borrow_mut() = Some(binding);
    }
    state
}

/// Read `atom` in a component and re-render when it changes. Passing a
/// different atom on a later render moves the subscription to it.
pub fn use_atom_value<T: Clone + 'static>(atom: &Atom<T>) -> T {
    let version = rediv::runtime::use_state(|| 0_u64);
    rediv::runtime::use_effect_with(SameAtom(atom.clone()), move |watched| {
        let binding = watched
            .0
            .subscribe(move |_| version.update(|v| *v = v.wrapping_add(1)));
        move || drop(binding)
    });
    atom.get()
}

/// Read part of a [`Store`] in a component and re-render when the store
/// changes. `selector` runs on every render, so it may capture current values.
///
/// The store of the first render is the one watched.
pub fn use_selector<S, A, T>(store: &Store<S, A>, selector: impl FnOnce(&S) -> T) -> T
where
    S: Clone + 'static,
    A: 'static,
{
    let version = rediv::runtime::use_state(|| 0_u64);
    let slot = rediv::runtime::use_ref(None::<Subscription>);
    if slot.borrow().is_none() {
        let binding = store.subscribe(move |_| version.update(|v| *v = v.wrapping_add(1)));
        *slot.borrow_mut() = Some(binding);
    }
    store.with_state(selector)
}

/// Compares atoms by identity, for use as an effect dependency.
struct SameAtom<T>(Atom<T>);

impl<T: Clone + 'static> PartialEq for SameAtom<T> {
    fn eq(&self, other: &Self) -> bool {
        self.0.same_atom(&other.0)
    }
}

/// Browser `localStorage` as a [`Storage`] backend, through the Rediv
/// runtime. Note: the runtime exposes get/set only, so
/// [`Storage::remove`] returns an error.
#[derive(Debug, Clone, Copy, Default)]
pub struct LocalStorage;

/// Browser `sessionStorage` as a [`Storage`] backend. Like
/// [`LocalStorage`], `remove` is not exposed by the runtime and errors.
#[derive(Debug, Clone, Copy, Default)]
pub struct SessionStorage;

// The error type is the runtime's `JsValue`; it is mapped without naming
// it so this crate needs no direct wasm-bindgen dependency.
fn js_error<E: std::fmt::Debug>(error: E) -> StorageError {
    StorageError(format!("browser storage operation failed: {error:?}"))
}

impl Storage for LocalStorage {
    fn get(&self, key: &str) -> Result<Option<String>, StorageError> {
        rediv::runtime::storage::local_get(key).map_err(js_error)
    }

    fn set(&self, key: &str, value: &str) -> Result<(), StorageError> {
        rediv::runtime::storage::local_set(key, value).map_err(js_error)
    }

    fn remove(&self, _key: &str) -> Result<(), StorageError> {
        Err(StorageError(
            "the Rediv runtime storage API has no remove operation".to_string(),
        ))
    }
}

impl Storage for SessionStorage {
    fn get(&self, key: &str) -> Result<Option<String>, StorageError> {
        rediv::runtime::storage::session_get(key).map_err(js_error)
    }

    fn set(&self, key: &str, value: &str) -> Result<(), StorageError> {
        rediv::runtime::storage::session_set(key, value).map_err(js_error)
    }

    fn remove(&self, _key: &str) -> Result<(), StorageError> {
        Err(StorageError(
            "the Rediv runtime storage API has no remove operation".to_string(),
        ))
    }
}

/// Restore `atom` from localStorage (if `key` exists), then keep saving
/// it on every change. The returned handle stops persisting when dropped.
/// Save errors after the initial load are ignored; use
/// [`persist_atom_with_error_handler`](crate::persist_atom_with_error_handler)
/// with [`LocalStorage`] if you need them.
pub fn persist_atom_to_local_storage<T: Clone + 'static>(
    atom: &Atom<T>,
    key: impl Into<String>,
    serialize: impl Fn(&T) -> Result<String, String> + 'static,
    deserialize: impl Fn(&str) -> Result<T, String>,
) -> Result<Subscription, StorageError> {
    let key = key.into();
    load_atom(atom, &LocalStorage, &key, deserialize)?;
    Ok(persist_atom(atom, LocalStorage, key, serialize))
}

/// Restore `store` from localStorage (if `key` exists), then keep saving
/// it after every change. See [`persist_atom_to_local_storage`].
pub fn persist_store_to_local_storage<S: Clone + 'static, A: 'static>(
    store: &Store<S, A>,
    key: impl Into<String>,
    serialize: impl Fn(&S) -> Result<String, String> + 'static,
    deserialize: impl Fn(&str) -> Result<S, String>,
) -> Result<Subscription, StorageError> {
    let key = key.into();
    load_store(store, &LocalStorage, &key, deserialize)?;
    Ok(persist_store(store, LocalStorage, key, serialize))
}
