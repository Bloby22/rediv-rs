//! Generated artifact cleanup command.

use crate::cli::project::Project;
use crate::error::Result;

pub fn execute(_project: &Project) -> Result<()> {
    for relative in [".rediv/generated", ".rediv/cache", "dist"] {
        let path = _project.root.join(relative);
        if path.is_dir() {
            std::fs::remove_dir_all(path)?;
        } else if path.is_file() {
            std::fs::remove_file(path)?;
        }
    }
    Ok(())
}
