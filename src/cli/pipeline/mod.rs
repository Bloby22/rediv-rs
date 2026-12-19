//! Native-to-WASM build pipeline stages.

pub mod assets;
pub mod bindgen;
pub mod cache;
pub mod cargo;
pub mod html;
pub mod transpile;
pub mod wasm_opt;
