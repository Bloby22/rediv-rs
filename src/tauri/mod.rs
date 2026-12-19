//! WASM-side bindings to Tauri APIs.

pub mod detect;
pub mod dialog;
pub mod events;
pub mod fs;
pub mod invoke;
pub mod window;

pub use detect::is_tauri;
