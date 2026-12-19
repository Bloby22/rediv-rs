//! Project root discovery and paths.

use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Project {
    pub root: PathBuf,
}

impl Project {
    pub fn discover(start: &Path) -> Option<Self> {
        start
            .ancestors()
            .find(|path| path.join("rediv.toml").is_file() || path.join("Cargo.toml").is_file())
            .map(Self::new)
    }

    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }
}
