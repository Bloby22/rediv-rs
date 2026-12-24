//! `rediv build [path]`: production bundle into `dist/`.
//!
//! Pipeline: Cargo compiles the WebAssembly (the exact artifact is
//! read from Cargo's JSON messages, so workspaces work), wasm-bindgen
//! generates `pkg/`, the project `index.html` shell is copied and
//! pointed at the bundle, and `public/` assets are copied alongside.
//! Everything is assembled in a staging directory first; the output
//! directory is replaced only after the whole build succeeds, so a
//! failed build never destroys the previous `dist/`.

use std::path::{Component, Path, PathBuf};
use std::time::Instant;

use crate::cli::args::BuildOptions;
use crate::cli::project::Project;
use crate::error::Result;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildReport {
    pub output: PathBuf,
    pub release: bool,
    pub bundle_stem: String,
    pub files: Vec<(PathBuf, u64)>,
    pub total_bytes: u64,
}

/// Default build used by `rediv dev` rebuilds.
pub fn execute(project: &Project) -> Result<BuildReport> {
    execute_with_options(project, &BuildOptions::default())
}

pub fn execute_with_options(project: &Project, options: &BuildOptions) -> Result<BuildReport> {
    let started = Instant::now();
    let root = absolute(&project.root)?;
    if !root.join("Cargo.toml").is_file() {
        return Err(crate::error::Error::new(format!(
            "cannot build {}: no Cargo.toml there; pass the project path: `rediv build <path>`",
            root.display()
        )));
    }
    let config = if root.join("rediv.toml").is_file() {
        Some(crate::cli::config::load(&root.join("rediv.toml"))?)
    } else {
        None
    };
    let output = resolve_output(&root, options, config.as_ref())?;
    validate_output(&root, &output)?;

    crate::cli::toolchain::ensure_wasm_target()?;
    crate::cli::toolchain::ensure_bindgen()?;
    if options.wasm_opt {
        crate::cli::toolchain::ensure_wasm_opt()?;
    }

    if options.package.is_none() && !root.join("build.rs").is_file() && has_rsx(&root.join("src")) {
        crate::cli::ui::warning(
            "src/ has .rsx files but there is no build.rs, so Cargo will not compile them; \
             add `rediv::compiler::build::rsx()` to build.rs",
        );
    }

    println!(
        "Building {} ({})…",
        root.display(),
        if options.release { "release" } else { "debug" }
    );
    let wasm_path = crate::cli::pipeline::cargo::build_wasm(
        &root,
        options.release,
        options.package.as_deref(),
        options.features.as_deref(),
    )?;
    let bundle_stem = wasm_path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .filter(|stem| !stem.is_empty())
        .ok_or_else(|| crate::error::Error::new("could not determine the bundle name"))?;
    let title = config
        .as_ref()
        .map(|config| config.name.trim().to_owned())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| bundle_stem.replace('_', "-"));

    let parent = output
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| root.clone());
    std::fs::create_dir_all(&parent)?;
    let staging = parent.join(format!(".rediv-build-{}-staging", std::process::id()));
    let _ = remove_path(&staging);
    let assembled = assemble(
        &root,
        &staging,
        &wasm_path,
        &bundle_stem,
        &title,
        options.wasm_opt,
    );
    if let Err(error) = assembled {
        let _ = remove_path(&staging);
        return Err(error);
    }
    if let Err(error) = publish(&staging, &output, options.clean) {
        let _ = remove_path(&staging);
        return Err(error);
    }

    let files = collect_files(&output)?;
    let total_bytes = files.iter().map(|(_, size)| *size).sum();
    let report = BuildReport {
        output: output.clone(),
        release: options.release,
        bundle_stem,
        files,
        total_bytes,
    };
    print_report(&report, started.elapsed());
    Ok(report)
}

/// Whether any `.rsx` file sits under `directory`.
pub(crate) fn has_rsx(directory: &Path) -> bool {
    std::fs::read_dir(directory).is_ok_and(|entries| {
        entries.flatten().any(|entry| {
            let path = entry.path();
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                has_rsx(&path)
            } else {
                path.extension().is_some_and(|e| e == "rsx")
            }
        })
    })
}

fn assemble(
    root: &Path,
    staging: &Path,
    wasm_path: &Path,
    bundle_stem: &str,
    title: &str,
    wasm_opt: bool,
) -> Result<()> {
    std::fs::create_dir_all(staging)?;
    crate::cli::pipeline::assets::copy_assets(&root.join("public"), staging)?;
    crate::cli::pipeline::bindgen::generate(wasm_path, &staging.join("pkg"), bundle_stem)?;
    if wasm_opt {
        crate::cli::pipeline::wasm_opt::optimize(
            &staging.join("pkg").join(format!("{bundle_stem}_bg.wasm")),
        )?;
    }
    crate::cli::pipeline::html::write_index(&staging.join("index.html"), title, bundle_stem, root)?;
    for required in [
        staging.join("index.html"),
        staging.join("pkg").join(format!("{bundle_stem}.js")),
        staging.join("pkg").join(format!("{bundle_stem}_bg.wasm")),
    ] {
        if !required.is_file() {
            return Err(crate::error::Error::new(format!(
                "build did not produce {}",
                required.display()
            )));
        }
    }
    Ok(())
}

/// Move the staged bundle into place. With `clean`, the old output is
/// swapped out only now that the new one is complete; without it, the
/// staged files are merged over the existing output.
fn publish(staging: &Path, output: &Path, clean: bool) -> Result<()> {
    if !clean {
        std::fs::create_dir_all(output)?;
        copy_tree(staging, output)?;
        return remove_path(staging);
    }
    if !output.exists() {
        return std::fs::rename(staging, output).map_err(Into::into);
    }
    let backup = output.with_file_name(format!(
        ".{}.rediv-old-{}",
        output
            .file_name()
            .map(|name| name.to_string_lossy())
            .unwrap_or_default(),
        std::process::id()
    ));
    let _ = remove_path(&backup);
    std::fs::rename(output, &backup)?;
    match std::fs::rename(staging, output) {
        Ok(()) => remove_path(&backup),
        Err(error) => {
            let _ = std::fs::rename(&backup, output);
            Err(error.into())
        }
    }
}

fn copy_tree(source: &Path, destination: &Path) -> Result<()> {
    std::fs::create_dir_all(destination)?;
    for entry in std::fs::read_dir(source)? {
        let entry = entry?;
        let target = destination.join(entry.file_name());
        if entry.path().is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else if entry.path().is_file() {
            std::fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

fn remove_path(path: &Path) -> Result<()> {
    if path.is_dir() && !path.is_symlink() {
        std::fs::remove_dir_all(path)?;
    } else if path.exists() || path.is_symlink() {
        std::fs::remove_file(path)?;
    }
    Ok(())
}

fn resolve_output(
    root: &Path,
    options: &BuildOptions,
    config: Option<&crate::cli::config::Config>,
) -> Result<PathBuf> {
    let configured = options
        .out_dir
        .clone()
        .or_else(|| {
            config
                .and_then(|config| config.out_dir.clone())
                .map(PathBuf::from)
        })
        .unwrap_or_else(|| PathBuf::from("dist"));
    if configured.is_absolute() {
        absolute(&configured)
    } else {
        absolute(&root.join(configured))
    }
}

/// Refuse output directories whose replacement would delete sources.
fn validate_output(root: &Path, output: &Path) -> Result<()> {
    let root_real = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let output_real = output
        .canonicalize()
        .unwrap_or_else(|_| output.to_path_buf());
    let protected = [
        root_real.clone(),
        root_real.join("src"),
        root_real.join("public"),
        root_real.join("crates"),
        root_real.join("examples"),
        root_real.join(".git"),
    ];
    if output_real.parent().is_none()
        || protected
            .iter()
            .any(|path| output_real == *path || path.starts_with(&output_real))
    {
        return Err(crate::error::Error::new(format!(
            "refusing to build into {}: replacing it would delete project sources; choose another --out-dir",
            output.display()
        )));
    }
    Ok(())
}

fn absolute(path: &Path) -> Result<PathBuf> {
    let joined = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()?.join(path)
    };
    let mut normalized = PathBuf::new();
    for component in joined.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                normalized.pop();
            }
            other => normalized.push(other.as_os_str()),
        }
    }
    Ok(normalized)
}

fn collect_files(directory: &Path) -> Result<Vec<(PathBuf, u64)>> {
    let mut files = Vec::new();
    collect_into(directory, directory, &mut files)?;
    files.sort();
    Ok(files)
}

fn collect_into(base: &Path, directory: &Path, files: &mut Vec<(PathBuf, u64)>) -> Result<()> {
    for entry in std::fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_into(base, &path, files)?;
        } else if path.is_file() {
            let relative = path.strip_prefix(base).unwrap_or(&path).to_path_buf();
            files.push((relative, entry.metadata()?.len()));
        }
    }
    Ok(())
}

fn print_report(report: &BuildReport, elapsed: std::time::Duration) {
    println!(
        "Built {} in {:.1}s ({})",
        report.output.display(),
        elapsed.as_secs_f64(),
        if report.release { "release" } else { "debug" }
    );
    for (file, size) in &report.files {
        println!("  {:<40} {}", file.display(), format_size(*size));
    }
    println!(
        "  {:<40} {}",
        format!("{} files", report.files.len()),
        format_size(report.total_bytes)
    );
    let serve_path = std::env::current_dir()
        .ok()
        .and_then(|cwd| {
            report
                .output
                .strip_prefix(cwd)
                .ok()
                .map(|path| path.to_path_buf())
        })
        .unwrap_or_else(|| report.output.clone());
    println!("Preview it with: rediv preview {}", serve_path.display());
}

fn format_size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}

#[cfg(test)]
mod tests {
    use super::{format_size, publish, validate_output};
    use std::path::PathBuf;

    fn fixture(name: &str) -> PathBuf {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let path = std::env::temp_dir().join(format!("rediv-build-{name}-{unique}"));
        std::fs::create_dir_all(&path).expect("fixture");
        path
    }

    #[test]
    fn publish_replaces_stale_output_and_merge_keeps_it() {
        let root = fixture("publish");
        let staging = root.join("staging");
        let output = root.join("dist");
        std::fs::create_dir_all(staging.join("pkg")).expect("staging");
        std::fs::create_dir_all(&output).expect("output");
        std::fs::write(staging.join("index.html"), "new").expect("index");
        std::fs::write(output.join("stale.txt"), "old").expect("stale");
        publish(&staging, &output, true).expect("publish");
        assert_eq!(
            std::fs::read_to_string(output.join("index.html")).expect("read"),
            "new"
        );
        assert!(!output.join("stale.txt").exists());

        let staging = root.join("staging2");
        std::fs::create_dir_all(&staging).expect("staging2");
        std::fs::write(staging.join("extra.txt"), "extra").expect("extra");
        publish(&staging, &output, false).expect("merge");
        assert!(output.join("index.html").is_file());
        assert!(output.join("extra.txt").is_file());
        std::fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn output_must_not_replace_sources() {
        let root = fixture("guard");
        std::fs::create_dir_all(root.join("src")).expect("src");
        assert!(validate_output(&root, &root).is_err());
        assert!(validate_output(&root, &root.join("src")).is_err());
        assert!(validate_output(&root, &root.join("dist")).is_ok());
        std::fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn formats_sizes() {
        assert_eq!(format_size(512), "512 B");
        assert_eq!(format_size(2048), "2.0 KB");
        assert_eq!(format_size(2 * 1024 * 1024), "2.00 MB");
    }
}
