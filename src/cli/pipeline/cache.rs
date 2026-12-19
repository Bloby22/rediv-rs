//! Incremental build cache data.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::error::Result;

#[derive(Debug, Default)]
pub struct Cache {
    files: HashMap<PathBuf, Option<SystemTime>>,
}

impl Cache {
    pub fn is_fresh(&self, path: &Path) -> bool {
        self.files
            .get(path)
            .is_some_and(|known| *known == path.metadata().and_then(|meta| meta.modified()).ok())
    }

    pub fn update(&mut self, path: &Path) -> Result<()> {
        let modified = path.metadata()?.modified()?;
        self.files.insert(path.to_path_buf(), Some(modified));
        Ok(())
    }
}
