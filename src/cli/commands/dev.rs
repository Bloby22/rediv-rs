//! `rediv dev`: build, serve `dist/`, watch sources, live-reload.
//!
//! Every debounced source change runs the same build as
//! `rediv build`. Success reloads the browser; failure keeps the
//! last working page on screen and shows the error as an overlay.

use std::sync::Arc;

use crate::cli::args::{BuildOptions, ServeOptions};
use crate::cli::project::Project;
use crate::cli::server::{Server, WatchConfig};
use crate::error::Result;

pub fn execute(project: &Project, options: &ServeOptions, no_build: bool) -> Result<()> {
    let dist = project.root.join("dist");
    if no_build {
        if !dist.join("index.html").is_file() {
            return Err(crate::error::Error::new(
                "--no-build needs an existing dist/index.html; run `rediv build` first",
            ));
        }
    } else {
        crate::cli::commands::build::execute_with_options(project, &dev_build_options())?;
    }

    let address = crate::cli::commands::serve::address_for(options, &project.root)?;
    let server = Server {
        address,
        live_reload: options.live_reload,
    };
    let watch = options.live_reload.then(|| {
        let rebuild_root = project.root.clone();
        let mut config = WatchConfig::new(
            project.root.clone(),
            Arc::new(move |_changed| {
                let project = Project::new(rebuild_root.clone());
                crate::cli::commands::build::execute_with_options(&project, &dev_build_options())?;
                crate::cli::ui::success("rebuilt, reloading");
                Ok(())
            }),
        );
        // Build output must not retrigger the rebuild that made it.
        config.ignore.push("dist".to_owned());
        config
    });
    println!(
        "Rediv dev server{}\n  Serving: {}",
        if options.live_reload {
            ", live reload on"
        } else {
            " (live reload off)"
        },
        dist.display()
    );
    if options.open {
        crate::cli::commands::serve::open_browser(&format!("http://{address}"));
    }
    server.serve_with_watch(&dist, watch)
}

/// Dev rebuilds use Cargo's debug profile: much faster to iterate,
/// while `rediv build` stays the production (release) bundle.
fn dev_build_options() -> BuildOptions {
    BuildOptions {
        release: false,
        ..BuildOptions::default()
    }
}
