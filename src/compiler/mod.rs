pub mod analyze;
pub mod build;
pub mod codegen;
pub mod frontend;
pub mod parser;

// Preserve flat module paths after grouping.
pub use frontend::{ast, diagnostics, format, lexer, source, sourcemap, span, token, visit};
