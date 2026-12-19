//! Compiler frontend: lexing, spans, AST and diagnostics.

pub mod ast;
pub mod diagnostics;
pub mod format;
pub mod lexer;
pub mod source;
pub mod sourcemap;
pub mod span;
pub mod token;
pub mod visit;
