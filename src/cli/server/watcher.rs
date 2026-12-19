//! Source file watch event types.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Debug, Clone)]
pub struct ChangeEvent {
    pub path: PathBuf,
}

pub fn snapshot(root: &Path) -> crate::error::Result<HashMap<PathBuf, SystemTime>> {
    let mut files = HashMap::new();
    collect_files(root, root, &mut files)?;
    Ok(files)
}

pub fn changed_files(
    root: &Path,
    previous: &mut HashMap<PathBuf, SystemTime>,
) -> crate::error::Result<Vec<ChangeEvent>> {
    let current = snapshot(root)?;
    let changes = current
        .iter()
        .filter(|(path, modified)| previous.get(*path) != Some(*modified))
        .map(|(path, _)| ChangeEvent { path: path.clone() })
        .collect();
    *previous = current;
    Ok(changes)
}

fn collect_files(
    root: &Path,
    directory: &Path,
    files: &mut HashMap<PathBuf, SystemTime>,
) -> crate::error::Result<()> {
    for entry in std::fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_files(root, &path, files)?;
        } else if path.is_file() {
            files.insert(
                path.strip_prefix(root).unwrap_or(&path).to_path_buf(),
                entry.metadata()?.modified()?,
            );
        }
    }
    Ok(())
}
