//! Single-page application path fallback.
//!
//! Existing files are served as-is and directories serve their
//! `index.html`. Unknown paths without a file extension fall back to
//! the root `index.html` so client-side routes work on refresh;
//! unknown paths *with* an extension (a missing `.js` or `.wasm`)
//! stay a real 404 instead of silently returning HTML.

use std::path::{Path, PathBuf};

pub fn resolve(root: &Path, request_path: &Path) -> PathBuf {
    let candidate = root.join(request_path);
    if let Ok(candidate) = candidate.canonicalize() {
        if candidate.starts_with(root) {
            if candidate.is_file() {
                return candidate;
            }
            if candidate.is_dir() {
                let index = candidate.join("index.html");
                if index.is_file() {
                    return index;
                }
            }
        }
    }
    if request_path.extension().is_none() {
        root.join("index.html")
    } else {
        // Deliberately nonexistent: the caller turns this into a 404.
        candidate
    }
}
