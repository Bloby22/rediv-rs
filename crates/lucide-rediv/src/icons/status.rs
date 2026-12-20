//! The `status` category, kept as re-exports.
//!
//! Icons now live in the per-letter modules with the full Lucide set;
//! this module re-exports the ones this category used to define so
//! existing `icons::status::...` paths keep working.

pub use super::{
    CIRCLE_ALERT, CIRCLE_CHECK, CODE, FILE, FOLDER, INFO, LOCK, SHIELD, TERMINAL, TRIANGLE_ALERT,
    ZAP,
};
