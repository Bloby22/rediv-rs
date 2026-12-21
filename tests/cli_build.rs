//! Build command integration tests that do not need a browser.
#![cfg(feature = "cli")]

use std::path::PathBuf;
use std::process::Command;

fn rediv() -> Command {
    Command::new(env!("CARGO_BIN_EXE_rediv"))
}

fn fixture() -> PathBuf {
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock after epoch")
        .as_nanos();
    let root = std::env::temp_dir().join(format!("rediv-build-cli-{unique}"));
    std::fs::create_dir_all(root.join("src")).expect("fixture dirs");
    std::fs::write(
        root.join("Cargo.toml"),
        "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .expect("manifest");
    root
}

#[test]
fn build_help_documents_path_profile_and_output() {
    let output = rediv().args(["help", "build"]).output().expect("run rediv");
    assert!(output.status.success());
    let help = String::from_utf8_lossy(&output.stdout);
    for expected in [
        "rediv build [path]",
        "--debug",
        "--out-dir",
        "--wasm-opt",
        "dist/pkg/",
    ] {
        assert!(help.contains(expected), "missing {expected} in:\n{help}");
    }
}

#[test]
fn build_rejects_unknown_flags_and_unsafe_output() {
    let output = rediv()
        .args(["build", "--bogus"])
        .output()
        .expect("run rediv");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown flag"));

    let root = fixture();
    let output = rediv()
        .arg("build")
        .arg(&root)
        .args(["--out-dir", "src"])
        .output()
        .expect("run rediv");
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("would delete project sources"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(root.join("src").is_dir());
    std::fs::remove_dir_all(root).expect("cleanup");
}
