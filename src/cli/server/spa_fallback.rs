//! Single-page application path fallback.

use std::path::{Path, PathBuf};

pub fn resolve(root: &Path, request_path: &Path) -> PathBuf {
    let candidate = root.join(request_path);
    if let Ok(candidate) = candidate.canonicalize() {
        if candidate.starts_with(root) && candidate.is_file() {
            return candidate;
        }
    }
    root.join("index.html")
}
