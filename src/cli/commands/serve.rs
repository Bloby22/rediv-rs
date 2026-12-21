//! `rediv serve` / `rediv preview`: live server without a build.
//!
//! `serve` watches the directory and reloads the browser on change,
//! which makes it a drop-in replacement for `python -m http.server`
//! while editing static output (for example an example's `pkg/`).
//! `preview` serves a finished build exactly as it is.

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::cli::args::ServeOptions;
use crate::cli::server::{Server, WatchConfig};
use crate::error::Result;

/// Open `url` in the default browser; failure is a warning, not an
/// error, because the server itself is already running.
pub fn open_browser(url: &str) {
    let mut command = if cfg!(target_os = "windows") {
        let mut command = std::process::Command::new("cmd");
        command.args(["/C", "start", "", url]);
        command
    } else if cfg!(target_os = "macos") {
        let mut command = std::process::Command::new("open");
        command.arg(url);
        command
    } else {
        let mut command = std::process::Command::new("xdg-open");
        command.arg(url);
        command
    };
    if command
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .is_err()
    {
        crate::cli::ui::warning(&format!("could not open a browser; visit {url}"));
    }
}

/// Load `rediv.toml` defaults from `directory` or its parents, if any.
pub fn config_for(directory: &Path) -> Option<crate::cli::config::Config> {
    directory.ancestors().find_map(|ancestor| {
        let path = ancestor.join("rediv.toml");
        path.is_file()
            .then(|| crate::cli::config::load(&path).ok())
            .flatten()
    })
}

pub fn address_for(options: &ServeOptions, directory: &Path) -> Result<SocketAddr> {
    let config = config_for(directory);
    let (host, port) = options.resolve(config.as_ref());
    format!("{host}:{port}").parse().map_err(|error| {
        crate::error::Error::new(format!("invalid server address {host}:{port}: {error}"))
    })
}

/// Which directory to serve when none was given: the project's
/// `dist/` after a build, else the current folder itself when it
/// already contains an `index.html` (a static example).
fn default_directory(current: &Path) -> Result<PathBuf> {
    if let Some(project) = crate::cli::project::Project::discover(current) {
        let dist = project.root.join("dist");
        if dist.join("index.html").is_file() {
            return Ok(dist);
        }
    }
    if current.join("index.html").is_file() {
        return Ok(current.to_path_buf());
    }
    Err(crate::error::Error::new(
        "nothing to serve: run `rediv build` first, or pass a directory: `rediv serve <directory>`",
    ))
}

pub fn execute(
    current: &Path,
    path: Option<&Path>,
    options: &ServeOptions,
    watch: bool,
    preview: bool,
) -> Result<()> {
    let directory = match path {
        Some(path) if path.is_absolute() => path.to_path_buf(),
        Some(path) => current.join(path),
        None => default_directory(current)?,
    };
    if !directory.is_dir() {
        return Err(crate::error::Error::new(format!(
            "cannot serve {}: not a directory",
            directory.display()
        )));
    }
    let address = address_for(options, &directory)?;
    let server = Server {
        address,
        live_reload: options.live_reload,
    };
    let watch_config =
        watch.then(|| WatchConfig::new(directory.clone(), Arc::new(|_changed| Ok(()))));
    let mode = if preview && !watch {
        "preview (no live reload)"
    } else if watch {
        "live server, reloading on change"
    } else {
        "static server"
    };
    println!("Rediv {mode}\n  Serving: {}", directory.display());
    if options.open {
        open_browser(&format!("http://{address}"));
    }
    server.serve_with_watch(&directory, watch_config)
}
