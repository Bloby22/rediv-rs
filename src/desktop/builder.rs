//! Tauri application builder entry point.

pub fn builder<R: tauri::Runtime>() -> tauri::Builder<R> {
    tauri::Builder::<R>::default()
}
