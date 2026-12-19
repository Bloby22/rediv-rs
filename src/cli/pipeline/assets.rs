//! Static asset collection stage.

use std::path::Path;

use crate::error::Result;

pub fn copy_assets(_source: &Path, _destination: &Path) -> Result<()> {
    if !_source.exists() {
        return Ok(());
    }
    std::fs::create_dir_all(_destination)?;
    for entry in std::fs::read_dir(_source)? {
        let entry = entry?;
        let source = entry.path();
        let destination = _destination.join(entry.file_name());
        if source.is_dir() {
            copy_assets(&source, &destination)?;
        } else if source.is_file() {
            std::fs::copy(source, destination)?;
        }
    }
    Ok(())
}
