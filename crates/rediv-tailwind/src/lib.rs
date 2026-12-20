//! Tailwind-style utility classes for Rediv, in pure Rust.
//!
//! Two halves, usable together or apart:
//!
//! - **Class building** — [`Classes`] and the [`cx!`] macro collect utility
//!   classes and resolve conflicts (later wins), like tailwind-merge.
//! - **CSS generation** — [`generate`] turns the classes you actually use
//!   into a stylesheet, with the Tailwind v4 palette, spacing scale and
//!   breakpoints. No Node, no Tailwind CLI, no build step: generate at
//!   build time, or inject at runtime on wasm32 with [`install`].
//!
//! ```
//! use rediv_tailwind::{cx, generate};
//!
//! let button = cx!("flex items-center gap-2 rounded-lg px-4 py-2",
//!                  "bg-blue-600 text-white", "hover:bg-blue-500");
//! let sheet = generate([button.as_slice().join(" ").as_str()]);
//! assert!(sheet.unknown.is_empty());
//! assert!(sheet.css.contains("background-color:"));
//! ```
//!
//! This is a subset of Tailwind CSS, not the whole framework: the common
//! layout, spacing, sizing, typography, colour, border, shadow and effect
//! utilities, stacked variants (`hover:`, `md:`, `dark:`, …), negative
//! values, opacity modifiers and arbitrary values. Unknown classes are
//! reported in [`Generated::unknown`] instead of being silently dropped.
//! See `NOTICE.md` for attribution.

pub mod classes;
pub mod css;
pub mod palette;
pub mod theme;

pub use classes::{Classes, IntoClasses};
pub use css::{Generated, generate, generate_from_source, generate_with};
pub use theme::{DarkMode, Theme};

#[cfg(all(feature = "rediv", target_arch = "wasm32"))]
mod inject;

#[cfg(all(feature = "rediv", target_arch = "wasm32"))]
pub use inject::{install, install_from_source, install_with};
