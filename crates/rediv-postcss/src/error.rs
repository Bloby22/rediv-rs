//! Errors and warnings reported while processing CSS.

use std::fmt;

/// A parse or plugin error, with the source position when known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub message: String,
    /// 1-based line, or 0 when unknown.
    pub line: usize,
    /// 1-based column, or 0 when unknown.
    pub column: usize,
}

impl Error {
    pub fn new(message: impl Into<String>, line: usize, column: usize) -> Self {
        Self {
            message: message.into(),
            line,
            column,
        }
    }

    pub fn message(message: impl Into<String>) -> Self {
        Self::new(message, 0, 0)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.line > 0 {
            write!(f, "{}:{}: {}", self.line, self.column, self.message)
        } else {
            write!(f, "{}", self.message)
        }
    }
}

impl std::error::Error for Error {}

/// A non-fatal problem a plugin noticed, like PostCSS `result.warnings()`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warning {
    pub plugin: String,
    pub message: String,
    pub line: usize,
    pub column: usize,
}

impl Warning {
    pub fn new(
        plugin: impl Into<String>,
        message: impl Into<String>,
        line: usize,
        column: usize,
    ) -> Self {
        Self {
            plugin: plugin.into(),
            message: message.into(),
            line,
            column,
        }
    }
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.line > 0 {
            write!(
                f,
                "{}:{}: {} ({})",
                self.line, self.column, self.message, self.plugin
            )
        } else {
            write!(f, "{} ({})", self.message, self.plugin)
        }
    }
}
