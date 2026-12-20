//! Persistence: save/load atoms and stores through a string [`Storage`].
//!
//! Serialization is bring-your-own: pass closures that turn your value
//! into a `String` and back (JSON via serde in your app, a plain
//! `to_string`/`parse`, …). This crate itself has no dependencies and
//! does not pick a format.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

use crate::atom::Atom;
use crate::store::Store;
use crate::subscription::Subscription;

/// Error from a [`Storage`] backend or from a (de)serialize closure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageError(pub String);

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "storage error: {}", self.0)
    }
}

impl std::error::Error for StorageError {}

impl From<String> for StorageError {
    fn from(message: String) -> Self {
        Self(message)
    }
}

impl From<&str> for StorageError {
    fn from(message: &str) -> Self {
        Self(message.to_string())
    }
}

/// A string key/value backend: browser localStorage on wasm32 (see the
/// bridge module), [`MemoryStorage`] in tests, or your own file/database
/// adapter.
pub trait Storage {
    fn get(&self, key: &str) -> Result<Option<String>, StorageError>;
    fn set(&self, key: &str, value: &str) -> Result<(), StorageError>;
    fn remove(&self, key: &str) -> Result<(), StorageError>;
}

/// In-memory [`Storage`]. Clones share the same map, so a clone can be
/// handed to [`persist_atom`] while the original inspects the result.
#[derive(Clone, Default)]
pub struct MemoryStorage {
    entries: Rc<RefCell<HashMap<String, String>>>,
}

impl MemoryStorage {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.entries.borrow().len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.borrow().is_empty()
    }

    pub fn clear(&self) {
        self.entries.borrow_mut().clear();
    }

    /// Snapshot of all entries, for debugging and tests.
    pub fn snapshot(&self) -> HashMap<String, String> {
        self.entries.borrow().clone()
    }
}

impl fmt::Debug for MemoryStorage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MemoryStorage")
            .field("entries", &*self.entries.borrow())
            .finish()
    }
}

impl Storage for MemoryStorage {
    fn get(&self, key: &str) -> Result<Option<String>, StorageError> {
        Ok(self.entries.borrow().get(key).cloned())
    }

    fn set(&self, key: &str, value: &str) -> Result<(), StorageError> {
        self.entries
            .borrow_mut()
            .insert(key.to_string(), value.to_string());
        Ok(())
    }

    fn remove(&self, key: &str) -> Result<(), StorageError> {
        self.entries.borrow_mut().remove(key);
        Ok(())
    }
}

/// Serialize `atom`'s current value and write it to `storage` under `key`.
pub fn save_atom<T: 'static>(
    atom: &Atom<T>,
    storage: &dyn Storage,
    key: &str,
    serialize: impl Fn(&T) -> Result<String, String>,
) -> Result<(), StorageError> {
    let serialized = atom.with(|value| serialize(value))?;
    storage.set(key, &serialized)
}

/// Read `key` from `storage`, deserialize it and set `atom` (notifying
/// subscribers). Returns `false` when the key is absent, leaving the atom
/// untouched.
pub fn load_atom<T: Clone + 'static>(
    atom: &Atom<T>,
    storage: &dyn Storage,
    key: &str,
    deserialize: impl Fn(&str) -> Result<T, String>,
) -> Result<bool, StorageError> {
    match storage.get(key)? {
        Some(raw) => {
            atom.set(deserialize(&raw)?);
            Ok(true)
        }
        None => Ok(false),
    }
}

/// Serialize `store`'s current state and write it to `storage` under `key`.
pub fn save_store<S: 'static, A: 'static>(
    store: &Store<S, A>,
    storage: &dyn Storage,
    key: &str,
    serialize: impl Fn(&S) -> Result<String, String>,
) -> Result<(), StorageError> {
    let serialized = store.with_state(|state| serialize(state))?;
    storage.set(key, &serialized)
}

/// Read `key` from `storage`, deserialize it and replace `store`'s state
/// via [`Store::set_state`]. Returns `false` when the key is absent.
pub fn load_store<S: Clone + 'static, A: 'static>(
    store: &Store<S, A>,
    storage: &dyn Storage,
    key: &str,
    deserialize: impl Fn(&str) -> Result<S, String>,
) -> Result<bool, StorageError> {
    match storage.get(key)? {
        Some(raw) => {
            store.set_state(deserialize(&raw)?);
            Ok(true)
        }
        None => Ok(false),
    }
}

/// Save `atom` to `storage` on every change. Errors are reported to
/// `on_error` and otherwise ignored (the atom keeps working). The
/// returned handle stops persisting when dropped.
///
/// This does not load or save the initial value; call [`load_atom`] first
/// if you want to restore, and [`save_atom`] if the initial value should
/// be written even before the first change.
pub fn persist_atom_with_error_handler<T: Clone + 'static>(
    atom: &Atom<T>,
    storage: impl Storage + 'static,
    key: impl Into<String>,
    serialize: impl Fn(&T) -> Result<String, String> + 'static,
    mut on_error: impl FnMut(StorageError) + 'static,
) -> Subscription {
    let key = key.into();
    atom.subscribe(move |value| {
        let result = serialize(value)
            .map_err(StorageError::from)
            .and_then(|serialized| storage.set(&key, &serialized));
        if let Err(error) = result {
            on_error(error);
        }
    })
}

/// Like [`persist_atom_with_error_handler`], silently ignoring errors.
pub fn persist_atom<T: Clone + 'static>(
    atom: &Atom<T>,
    storage: impl Storage + 'static,
    key: impl Into<String>,
    serialize: impl Fn(&T) -> Result<String, String> + 'static,
) -> Subscription {
    persist_atom_with_error_handler(atom, storage, key, serialize, |_| {})
}

/// Save `store`'s state to `storage` after every change (including
/// [`Store::set_state`]). Errors go to `on_error`. The returned handle
/// stops persisting when dropped.
pub fn persist_store_with_error_handler<S: Clone + 'static, A: 'static>(
    store: &Store<S, A>,
    storage: impl Storage + 'static,
    key: impl Into<String>,
    serialize: impl Fn(&S) -> Result<String, String> + 'static,
    mut on_error: impl FnMut(StorageError) + 'static,
) -> Subscription {
    let key = key.into();
    store.subscribe(move |state| {
        let result = serialize(state)
            .map_err(StorageError::from)
            .and_then(|serialized| storage.set(&key, &serialized));
        if let Err(error) = result {
            on_error(error);
        }
    })
}

/// Like [`persist_store_with_error_handler`], silently ignoring errors.
pub fn persist_store<S: Clone + 'static, A: 'static>(
    store: &Store<S, A>,
    storage: impl Storage + 'static,
    key: impl Into<String>,
    serialize: impl Fn(&S) -> Result<String, String> + 'static,
) -> Subscription {
    persist_store_with_error_handler(store, storage, key, serialize, |_| {})
}

impl<T: 'static> Atom<T> {
    /// Method form of [`save_atom`].
    pub fn save_to(
        &self,
        storage: &dyn Storage,
        key: &str,
        serialize: impl Fn(&T) -> Result<String, String>,
    ) -> Result<(), StorageError> {
        save_atom(self, storage, key, serialize)
    }
}

impl<T: Clone + 'static> Atom<T> {
    /// Method form of [`load_atom`].
    pub fn load_from(
        &self,
        storage: &dyn Storage,
        key: &str,
        deserialize: impl Fn(&str) -> Result<T, String>,
    ) -> Result<bool, StorageError> {
        load_atom(self, storage, key, deserialize)
    }
}

impl<S: 'static, A: 'static> Store<S, A> {
    /// Method form of [`save_store`].
    pub fn save_to(
        &self,
        storage: &dyn Storage,
        key: &str,
        serialize: impl Fn(&S) -> Result<String, String>,
    ) -> Result<(), StorageError> {
        save_store(self, storage, key, serialize)
    }
}

impl<S: Clone + 'static, A: 'static> Store<S, A> {
    /// Method form of [`load_store`].
    pub fn load_from(
        &self,
        storage: &dyn Storage,
        key: &str,
        deserialize: impl Fn(&str) -> Result<S, String>,
    ) -> Result<bool, StorageError> {
        load_store(self, storage, key, deserialize)
    }
}
