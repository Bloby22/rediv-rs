//! Polling file watcher for the live server.
//!
//! Polling (instead of an OS notification crate) keeps the CLI
//! dependency-free and behaves the same on Windows, macOS and Linux.
//! A snapshot is just path -> (modified time, length); build output
//! directories are ignored so a rebuild never retriggers itself.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Debug, Clone)]
pub struct ChangeEvent {
    pub path: PathBuf,
}

/// Directory names never watched: build output and VCS metadata.
pub const IGNORED_DIRECTORIES: &[&str] = &[".git", "target", ".rediv", "node_modules"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileStamp {
    modified: SystemTime,
    len: u64,
}

pub type Snapshot = HashMap<PathBuf, FileStamp>;

/// Take a snapshot of every file under `root`, skipping
/// `ignored_directories` (matched by directory name at any depth).
pub fn snapshot(root: &Path, ignored_directories: &[&str]) -> crate::error::Result<Snapshot> {
    let mut files = HashMap::new();
    collect_files(root, root, ignored_directories, &mut files)?;
    Ok(files)
}

/// Compare `root` against `previous`, update `previous` in place and
/// return the files that were created, modified or deleted.
pub fn changed_files(
    root: &Path,
    previous: &mut Snapshot,
    ignored_directories: &[&str],
) -> crate::error::Result<Vec<ChangeEvent>> {
    let current = snapshot(root, ignored_directories)?;
    let mut changes: Vec<ChangeEvent> = current
        .iter()
        .filter(|(path, stamp)| previous.get(*path) != Some(*stamp))
        .map(|(path, _)| ChangeEvent { path: path.clone() })
        .collect();
    changes.extend(
        previous
            .keys()
            .filter(|path| !current.contains_key(*path))
            .map(|path| ChangeEvent { path: path.clone() }),
    );
    changes.sort_by(|a, b| a.path.cmp(&b.path));
    *previous = current;
    Ok(changes)
}

fn collect_files(
    root: &Path,
    directory: &Path,
    ignored_directories: &[&str],
    files: &mut Snapshot,
) -> crate::error::Result<()> {
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        // A directory deleted mid-scan is a change, not a fatal error.
        Err(_) if directory != root => return Ok(()),
        Err(error) => return Err(error.into()),
    };
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            let name = entry.file_name();
            if ignored_directories.iter().any(|ignored| name == *ignored) {
                continue;
            }
            collect_files(root, &path, ignored_directories, files)?;
        } else if path.is_file() {
            let metadata = entry.metadata()?;
            files.insert(
                path.strip_prefix(root).unwrap_or(&path).to_path_buf(),
                FileStamp {
                    modified: metadata.modified()?,
                    len: metadata.len(),
                },
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    use super::{IGNORED_DIRECTORIES, changed_files, snapshot};

    fn fixture() -> std::path::PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after epoch")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("rediv-watch-{unique}"));
        std::fs::create_dir_all(root.join("src")).expect("fixture dirs");
        std::fs::create_dir_all(root.join("target")).expect("fixture target");
        std::fs::write(root.join("src/main.rsx"), "one").expect("fixture file");
        std::fs::write(root.join("target/junk"), "ignored").expect("ignored file");
        root
    }

    #[test]
    fn detects_edits_creations_and_deletions_but_ignores_build_output() {
        let root = fixture();
        let mut previous = snapshot(&root, IGNORED_DIRECTORIES).expect("snapshot");
        assert_eq!(previous.len(), 1, "target/ must not be watched");

        std::thread::sleep(Duration::from_millis(10));
        std::fs::write(root.join("src/main.rsx"), "one, edited").expect("edit");
        std::fs::write(root.join("src/new.rs"), "new").expect("create");
        std::fs::write(root.join("target/junk"), "still ignored").expect("ignored edit");
        let changes = changed_files(&root, &mut previous, IGNORED_DIRECTORIES).expect("changes");
        let paths: Vec<String> = changes
            .iter()
            .map(|change| change.path.display().to_string())
            .collect();
        assert_eq!(paths, ["src/main.rsx", "src/new.rs"]);

        std::fs::remove_file(root.join("src/new.rs")).expect("delete");
        let changes = changed_files(&root, &mut previous, IGNORED_DIRECTORIES).expect("changes");
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].path, std::path::Path::new("src/new.rs"));

        std::fs::remove_dir_all(root).expect("cleanup");
    }
}
