//! PostCSS-style CSS processing for Rediv, in pure Rust.
//!
//! A parser, a plugin pipeline and the transforms people reach for in the
//! PostCSS ecosystem — no Node, no PostCSS CLI, no build step: process at
//! build time, or inject at runtime on wasm32 with `install`.
//!
//! ```
//! use rediv_postcss::Processor;
//!
//! let css = ".card { color: red; &:hover { color: blue; } user-select: none; }";
//! let out = Processor::preset().process(css).unwrap();
//! assert!(out.css.contains(".card:hover"));
//! assert!(out.css.contains("-webkit-user-select: none"));
//! ```
//!
//! Built-in plugins: [`NestingPlugin`], [`CustomMediaPlugin`],
//! [`CustomPropertiesPlugin`], [`AutoprefixerPlugin`], [`ImportPlugin`]
//! and [`MinifyPlugin`]. Write your own with the [`Plugin`] trait or
//! [`plugin_fn`]. [`Processor::preset`] wires up the common ones.
//!
//! This is a subset of PostCSS, not the whole ecosystem: the parser is
//! structural (it does not validate properties or values), autoprefixer
//! uses a curated prefix table instead of a Can I Use database, and there
//! is no source-map support. See `NOTICE.md` for attribution.

pub mod ast;
pub mod error;
pub mod parser;
pub mod plugin;
pub mod plugins;
pub mod printer;

pub use ast::{AtRule, Comment, Declaration, Node, Rule, Stylesheet};
pub use error::{Error, Warning};
pub use parser::parse;
pub use plugin::{Context, Output, Plugin, Processor, plugin_fn};
pub use plugins::{
    AutoprefixerPlugin, CustomMediaPlugin, CustomPropertiesPlugin, ImportPlugin, MinifyPlugin,
    NestingPlugin,
};
pub use printer::{Options, print};

#[cfg(all(feature = "rediv", target_arch = "wasm32"))]
mod inject;

#[cfg(all(feature = "rediv", target_arch = "wasm32"))]
pub use inject::{install, install_with};
