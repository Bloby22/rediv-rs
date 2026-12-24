//! Public crate entry point and feature-gated module exports.

pub mod error;
pub mod prelude;
pub mod util;
pub mod version;

#[cfg(all(feature = "compiler", not(target_arch = "wasm32")))]
pub mod compiler;

#[cfg(all(feature = "cli", not(target_arch = "wasm32")))]
pub mod cli;

#[cfg(all(feature = "web", target_arch = "wasm32"))]
pub mod runtime;

#[cfg(all(feature = "tauri", target_arch = "wasm32"))]
pub mod tauri;

#[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
pub mod desktop;

/// Include a template compiled by
/// [`compiler::build::rsx`](https://github.com/rediv-rs/rediv-rs#rsx-syntax-guide),
/// by its path under `src/`.
#[macro_export]
macro_rules! include_rsx {
    ($path:literal) => {
        include!(concat!(env!("OUT_DIR"), "/rsx/", $path, ".rs"));
    };
}
