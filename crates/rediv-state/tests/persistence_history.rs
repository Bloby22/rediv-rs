use std::cell::RefCell;
use std::rc::Rc;

use rediv_state::{
    Atom, History, MemoryStorage, Storage, StorageError, Store, load_atom, load_store,
    persist_atom, persist_atom_with_error_handler, persist_store, save_atom, save_store,
};

fn serialize_i32(value: &i32) -> Result<String, String> {
    Ok(value.to_string())
}

fn deserialize_i32(raw: &str) -> Result<i32, String> {
    raw.parse()
        .map_err(|error: std::num::ParseIntError| error.to_string())
}

#[test]
fn memory_storage_basics() {
    let storage = MemoryStorage::new();
    assert!(storage.is_empty());
    assert_eq!(storage.get("missing").unwrap(), None);
    storage.set("k", "v").unwrap();
    assert_eq!(storage.get("k").unwrap(), Some("v".to_string()));
    assert_eq!(storage.len(), 1);
    // Clones share the map.
    let clone = storage.clone();
    clone.set("k2", "v2").unwrap();
    assert_eq!(storage.len(), 2);
    assert_eq!(storage.snapshot().get("k2").map(String::as_str), Some("v2"));
    storage.remove("k").unwrap();
    assert_eq!(storage.get("k").unwrap(), None);
    storage.clear();
    assert!(storage.is_empty());
}

#[test]
fn save_and_load_atom() {
    let storage = MemoryStorage::new();
    let atom = Atom::new(42);
    save_atom(&atom, &storage, "count", serialize_i32).unwrap();
    assert_eq!(storage.get("count").unwrap(), Some("42".to_string()));

    let restored = Atom::new(0);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let in_sub = seen.clone();
    let _sub = restored.subscribe(move |value| in_sub.borrow_mut().push(*value));
    assert!(load_atom(&restored, &storage, "count", deserialize_i32).unwrap());
    assert_eq!(restored.get(), 42);
    assert_eq!(*seen.borrow(), vec![42]); // load notifies

    // Missing key: no change, Ok(false).
    assert!(!load_atom(&restored, &storage, "nope", deserialize_i32).unwrap());
    assert_eq!(restored.get(), 42);

    // Method forms.
    atom.save_to(&storage, "count2", serialize_i32).unwrap();
    let other = Atom::new(0);
    assert!(
        other
            .load_from(&storage, "count2", deserialize_i32)
            .unwrap()
    );
    assert_eq!(other.get(), 42);
}

#[test]
fn load_errors_are_reported() {
    let storage = MemoryStorage::new();
    storage.set("count", "not a number").unwrap();
    let atom = Atom::new(1);
    let error = load_atom(&atom, &storage, "count", deserialize_i32).unwrap_err();
    assert!(error.to_string().contains("storage error"));
    assert_eq!(atom.get(), 1); // untouched

    let serialize_error = save_atom(&atom, &storage, "x", |_| Err("nope".to_string()));
    assert_eq!(serialize_error, Err(StorageError("nope".to_string())));
}

#[test]
fn persist_atom_saves_on_change_until_dropped() {
    let storage = MemoryStorage::new();
    let atom = Atom::new(1);
    let subscription = persist_atom(&atom, storage.clone(), "count", serialize_i32);

    // Initial value is not saved until the first change.
    assert_eq!(storage.get("count").unwrap(), None);
    atom.set(2);
    assert_eq!(storage.get("count").unwrap(), Some("2".to_string()));
    atom.set(3);
    assert_eq!(storage.get("count").unwrap(), Some("3".to_string()));

    drop(subscription);
    atom.set(4);
    assert_eq!(storage.get("count").unwrap(), Some("3".to_string()));
}

struct FailingStorage;

impl Storage for FailingStorage {
    fn get(&self, _key: &str) -> Result<Option<String>, StorageError> {
        Err(StorageError("disk on fire".to_string()))
    }
    fn set(&self, _key: &str, _value: &str) -> Result<(), StorageError> {
        Err(StorageError("disk on fire".to_string()))
    }
    fn remove(&self, _key: &str) -> Result<(), StorageError> {
        Err(StorageError("disk on fire".to_string()))
    }
}

#[test]
fn persist_errors_go_to_handler_and_atom_keeps_working() {
    let atom = Atom::new(0);
    let errors = Rc::new(RefCell::new(Vec::new()));
    let in_handler = errors.clone();
    let _sub = persist_atom_with_error_handler(
        &atom,
        FailingStorage,
        "count",
        serialize_i32,
        move |error| in_handler.borrow_mut().push(error.to_string()),
    );
    atom.set(1);
    assert_eq!(atom.get(), 1);
    assert_eq!(errors.borrow().len(), 1);
    assert!(errors.borrow()[0].contains("disk on fire"));
}

#[derive(Clone, PartialEq, Debug)]
struct Settings {
    volume: i32,
    muted: bool,
}

enum SettingsAction {
    SetVolume(i32),
}

fn settings_store() -> Store<Settings, SettingsAction> {
    Store::new(
        Settings {
            volume: 5,
            muted: false,
        },
        |state, action| match action {
            SettingsAction::SetVolume(volume) => state.volume = *volume,
        },
    )
}

fn serialize_settings(settings: &Settings) -> Result<String, String> {
    Ok(format!("{}:{}", settings.volume, settings.muted))
}

fn deserialize_settings(raw: &str) -> Result<Settings, String> {
    let (volume, muted) = raw.split_once(':').ok_or("bad format")?;
    Ok(Settings {
        volume: volume.parse().map_err(|_| "bad volume")?,
        muted: muted.parse().map_err(|_| "bad muted")?,
    })
}

#[test]
fn save_load_and_persist_store() {
    let storage = MemoryStorage::new();
    let store = settings_store();
    store.dispatch(SettingsAction::SetVolume(8));
    save_store(&store, &storage, "settings", serialize_settings).unwrap();
    assert_eq!(
        storage.get("settings").unwrap(),
        Some("8:false".to_string())
    );

    let restored = settings_store();
    assert!(load_store(&restored, &storage, "settings", deserialize_settings).unwrap());
    assert_eq!(restored.get_state().volume, 8);
    assert!(!load_store(&restored, &storage, "missing", deserialize_settings).unwrap());

    let _persist = persist_store(&store, storage.clone(), "settings", serialize_settings);
    store.dispatch(SettingsAction::SetVolume(3));
    assert_eq!(
        storage.get("settings").unwrap(),
        Some("3:false".to_string())
    );
    // set_state also persists (plain subscribers fire).
    store.set_state(Settings {
        volume: 1,
        muted: true,
    });
    assert_eq!(storage.get("settings").unwrap(), Some("1:true".to_string()));
}

#[test]
fn history_undo_redo() {
    let history = History::new("a".to_string());
    assert_eq!(history.present(), "a");
    assert!(!history.can_undo());
    assert!(!history.undo());

    history.set("b".to_string());
    history.set("c".to_string());
    assert_eq!(history.past(), vec!["a".to_string(), "b".to_string()]);
    assert!(history.can_undo());

    assert!(history.undo());
    assert_eq!(history.present(), "b");
    assert!(history.can_redo());
    assert_eq!(history.future(), vec!["c".to_string()]);

    assert!(history.undo());
    assert_eq!(history.present(), "a");
    assert!(!history.undo());

    assert!(history.redo());
    assert_eq!(history.present(), "b");
    assert!(history.redo());
    assert_eq!(history.present(), "c");
    assert!(!history.redo());
}

#[test]
fn history_new_set_clears_future() {
    let history = History::new(1);
    history.set(2);
    history.undo();
    assert!(history.can_redo());
    history.set(3);
    assert!(!history.can_redo());
    assert_eq!(history.present(), 3);
    assert_eq!(history.past(), vec![1]);
}

#[test]
fn history_limit_trims_oldest() {
    let history = History::with_limit(0, 2);
    history.set(1);
    history.set(2);
    history.set(3);
    assert_eq!(history.limit(), 2);
    assert_eq!(history.past_len(), 2);
    assert_eq!(history.past(), vec![1, 2]);

    history.set_limit(1);
    assert_eq!(history.past(), vec![2]);
    assert!(history.undo());
    assert_eq!(history.present(), 2);
    assert!(!history.undo());

    let no_history = History::with_limit(0, 0);
    no_history.set(1);
    assert!(!no_history.can_undo());
}

#[test]
fn history_subscribers_and_if_changed() {
    let history = History::new(1);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let in_sub = seen.clone();
    let _sub = history.subscribe(move |value| in_sub.borrow_mut().push(*value));

    assert!(!history.set_if_changed(1));
    assert!(history.set_if_changed(2));
    assert!(!history.update_if_changed(|value| *value = 2));
    history.update(|value| *value += 10);
    history.undo();
    history.redo();
    assert_eq!(*seen.borrow(), vec![2, 12, 2, 12]);
    assert_eq!(history.get(), 12);
}

#[test]
fn history_clear_and_clone_shares() {
    let history = History::new(1);
    let clone = history.clone();
    clone.set(2);
    assert_eq!(history.present(), 2);
    history.clear();
    assert!(!history.can_undo());
    assert_eq!(history.present(), 2);
    assert_eq!(history.future_len(), 0);
}
