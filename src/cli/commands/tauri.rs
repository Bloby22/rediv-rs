//! Tauri development and build commands.

use crate::cli::project::Project;
use crate::error::Result;

pub fn dev(_project: &Project) -> Result<()> {
    run_tauri(_project, "dev")
}

pub fn build(_project: &Project) -> Result<()> {
    run_tauri(_project, "build")
}

fn run_tauri(project: &Project, action: &str) -> Result<()> {
    let status = std::process::Command::new("cargo")
        .args(["tauri", action])
        .current_dir(&project.root)
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(crate::error::Error::new(format!("tauri {action} failed")))
    }
}
