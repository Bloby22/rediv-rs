//! A Sass (SCSS) compiler for Rediv, in pure Rust.
//!
//! Variables, nesting, mixins, functions, modules and control flow —
//! no Node, no Dart Sass, no build step: compile at build time, or inject
//! at runtime on wasm32 with `install`.
//!
//! ```
//! use rediv_sass::compile;
//!
//! let scss = "$brand: #7c3aed; .card { color: $brand; &:hover { color: lighten($brand, 10%); } }";
//! let out = compile(scss).unwrap();
//! assert!(out.css.contains(".card:hover"));
//! ```
//!
//! Supported: `$variables` with `!default`/`!global` and block scoping,
//! nested rules with `&` (including suffixes like `&-primary`), selector
//! lists, `@mixin`/`@include` with arguments, defaults, rest arguments
//! and `@content`, `@function`/`@return`, `@if`/`@for`/`@each`/`@while`,
//! `@use` modules with namespaces, `as *` and `with (…)` configuration,
//! `@import` of partials, `@extend` with placeholders, interpolation
//! `#{…}`, arithmetic with units, lists and maps, and the common
//! built-in functions (colour, math, list, map, string). Sources for
//! `@use`/`@import` come from an in-memory map, so the same code runs at
//! build time and on wasm32.
//!
//! This is a subset of Sass, not Dart Sass: no indented `.sass` syntax,
//! no `@at-root`, selector functions or source maps, and `@forward` is
//! treated as `@use … as *`. See `NOTICE.md` for attribution.

pub mod ast;
pub mod error;
pub mod eval;
pub mod expr;
pub mod functions;
pub mod parser;
pub mod printer;
pub mod value;

use std::collections::HashMap;

pub use error::Error;
pub use printer::Style;
pub use value::Value;

/// The result of compiling: CSS plus `@warn`/`@debug` output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    pub css: String,
    pub warnings: Vec<String>,
}

/// Compile SCSS with default options and no importable sources.
pub fn compile(scss: &str) -> Result<Output, Error> {
    Compiler::new().compile(scss)
}

/// A configured SCSS compiler.
#[derive(Debug, Clone, Default)]
pub struct Compiler {
    sources: HashMap<String, String>,
    style: Style,
    entry: String,
}

impl Compiler {
    pub fn new() -> Self {
        Self {
            sources: HashMap::new(),
            style: Style::Expanded,
            entry: "input.scss".to_string(),
        }
    }

    /// Add a source that `@use`/`@import` can load, e.g.
    /// `.add_source("theme/_colors.scss", "$brand: red;")`. Partial
    /// resolution (`_colors.scss`, `colors.scss`, `_index.scss`) works
    /// the way Sass does it.
    pub fn add_source(mut self, path: impl Into<String>, scss: impl Into<String>) -> Self {
        self.sources.insert(path.into(), scss.into());
        self
    }

    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    /// The entry file's path, used to resolve relative `@use`/`@import`.
    pub fn entry(mut self, path: impl Into<String>) -> Self {
        self.entry = path.into();
        self
    }

    pub fn compile(&self, scss: &str) -> Result<Output, Error> {
        let mut state = eval::CompilerState::new(self.sources.clone());
        let nodes = state.compile(scss, &self.entry)?;
        Ok(Output {
            css: printer::print(&nodes, self.style),
            warnings: state.warnings,
        })
    }
}

#[cfg(all(feature = "rediv", target_arch = "wasm32"))]
mod inject;

#[cfg(all(feature = "rediv", target_arch = "wasm32"))]
pub use inject::{install, install_with};
