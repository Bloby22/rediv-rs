//! Lucide-style SVG icons for Rediv, plus plain SVG strings anywhere.
//!
//! Each icon is a static [`IconData`] constant on Lucide's 24x24 stroked
//! grid. Inside a Rediv component (wasm32, `rediv` feature, on by default)
//! render one with [`icon`]; anywhere else, [`IconData::svg`] produces the
//! markup as a string.
//!
//! ```ignore
//! use lucide_rediv::{icon, icons::CHECK, IconProps};
//! use rediv::prelude::*;
//!
//! fn saved_badge() -> Element {
//!     el("span")
//!         .class("badge")
//!         .child(icon(CHECK, IconProps::new().size(16)))
//!         .child("Saved")
//!         .build()
//! }
//! ```
//!
//! ```
//! use lucide_rediv::{icons, IconProps};
//!
//! let svg = icons::by_name("arrow-right")
//!     .expect("shipped icon")
//!     .svg(IconProps::new().size(20).title("Continue"));
//! assert!(svg.contains("viewBox=\"0 0 24 24\""));
//! ```
//!
//! Icons are decorative (`aria-hidden`) unless [`IconProps::title`] gives
//! them an accessible name. Colour defaults to `currentColor`, so an icon
//! follows the surrounding text colour unless [`IconProps::color`] or a CSS
//! class overrides it.
//!
//! This crate ships a curated subset of [Lucide](https://lucide.dev) icons,
//! not the full catalogue; see [`icons::ALL`] for what is included and
//! `NOTICE.md` for attribution.

pub mod icon;
pub mod icons;
pub mod props;
pub mod shape;

#[cfg(all(feature = "rediv", target_arch = "wasm32"))]
mod component;

#[cfg(all(feature = "rediv", target_arch = "wasm32"))]
pub use component::{icon, icon_by_name};
pub use icon::IconData;
pub use props::{Dimension, IconProps};
pub use shape::Shape;
