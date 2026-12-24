//! Cargo invocation stage.
//!
//! Cargo runs with `--message-format=json` so the build learns the exact
//! `.wasm` artifact Cargo produced. That matters for workspaces and
//! `CARGO_TARGET_DIR`, where guessing a path under the project is wrong.

use std::path::{Path, PathBuf};

use crate::error::Result;

/// Compile for `wasm32-unknown-unknown` and return the `.wasm` artifact.
pub fn build_wasm(
    project_root: &Path,
    release: bool,
    package: Option<&str>,
    features: Option<&str>,
) -> Result<PathBuf> {
    let mut command = std::process::Command::new("cargo");
    command
        .args([
            "build",
            "--target",
            "wasm32-unknown-unknown",
            "--message-format=json",
        ])
        .current_dir(project_root);
    if release {
        command.arg("--release");
    }
    if let Some(package) = package {
        command.args(["--package", package]);
    }
    if let Some(features) = features {
        command.args(["--features", features]);
    }
    let output = command.output()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    if !output.status.success() {
        let diagnostics = rendered_diagnostics(&stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        // A failing build script (such as a broken `.rsx` file) explains
        // itself on stderr, while stdout may only hold warnings.
        let detail = if stderr.contains("custom build command") {
            format!("{diagnostics}\n{}", stderr.trim())
        } else if !diagnostics.trim().is_empty() {
            diagnostics
        } else if !stderr.trim().is_empty() {
            stderr.trim().to_owned()
        } else {
            "cargo build failed without diagnostics".to_owned()
        };
        return Err(crate::error::Error::new(format!(
            "WASM cargo build failed:\n{detail}"
        )));
    }
    select_wasm_artifact(&stdout, project_root, package)
}

fn select_wasm_artifact(
    messages: &str,
    project_root: &Path,
    package: Option<&str>,
) -> Result<PathBuf> {
    // Dependencies can be cdylibs too (the rediv runtime is), so a
    // build may report several .wasm artifacts. The project's own is
    // the one whose manifest is the project Cargo.toml; in a workspace
    // `--package` names it instead.
    let project_manifest = project_root.join("Cargo.toml");
    let mut own: Vec<PathBuf> = Vec::new();
    let mut named: Vec<PathBuf> = Vec::new();
    let mut all: Vec<PathBuf> = Vec::new();
    for line in messages.lines() {
        if !line.contains("\"reason\":\"compiler-artifact\"") {
            continue;
        }
        let manifest = json_string_field(line, "manifest_path").map(PathBuf::from);
        let package_id = json_string_field(line, "package_id").unwrap_or_default();
        for filename in json_string_array(line, "filenames") {
            let path = PathBuf::from(filename);
            if !path
                .extension()
                .is_some_and(|extension| extension == "wasm")
            {
                continue;
            }
            if !all.contains(&path) {
                all.push(path.clone());
            }
            if manifest.as_deref() == Some(project_manifest.as_path()) && !own.contains(&path) {
                own.push(path.clone());
            }
            if let Some(package) = package {
                let stem = package.replace('-', "_");
                let matches = path
                    .file_stem()
                    .is_some_and(|name| name.to_string_lossy() == stem)
                    || package_id.contains(&format!("#{package}@"));
                if matches && !named.contains(&path) {
                    named.push(path);
                }
            }
        }
    }
    let mut artifacts = if package.is_some() && !named.is_empty() {
        named
    } else if !own.is_empty() {
        own
    } else {
        all
    };
    match artifacts.len() {
        1 => Ok(artifacts.remove(0)),
        0 => Err(crate::error::Error::new(
            "cargo build succeeded but produced no .wasm artifact; the project needs a library target with crate-type = [\"cdylib\"]",
        )),
        _ => Err(crate::error::Error::new(format!(
            "cargo build produced several .wasm artifacts ({}); choose one with `rediv build --package <name>` or pass the project path",
            artifacts
                .iter()
                .map(|path| path.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ))),
    }
}

fn rendered_diagnostics(messages: &str) -> String {
    let mut rendered = Vec::new();
    for line in messages.lines() {
        if let Some(text) = json_string_field(line, "rendered") {
            if !text.trim().is_empty() && !rendered.contains(&text) {
                rendered.push(text);
            }
        }
    }
    rendered.join("\n")
}

fn json_string_array(json: &str, field: &str) -> Vec<String> {
    let Some(start) = json.find(&format!("\"{field}\":[")) else {
        return Vec::new();
    };
    let mut rest = &json[start + field.len() + 4..];
    let mut values = Vec::new();
    loop {
        rest = rest.trim_start();
        if rest.starts_with(']') || rest.is_empty() {
            break;
        }
        if let Some(after_comma) = rest.strip_prefix(',') {
            rest = after_comma;
            continue;
        }
        match decode_json_string(rest) {
            Some((value, consumed)) => {
                values.push(value);
                rest = &rest[consumed..];
            }
            None => break,
        }
    }
    values
}

fn json_string_field(json: &str, field: &str) -> Option<String> {
    let marker = format!("\"{field}\":\"");
    let start = json.find(&marker)? + marker.len() - 1;
    decode_json_string(&json[start..]).map(|(value, _)| value)
}

fn decode_json_string(input: &str) -> Option<(String, usize)> {
    let bytes = input.as_bytes();
    if bytes.first() != Some(&b'"') {
        return None;
    }
    let mut value = String::new();
    let mut index = 1;
    while index < bytes.len() {
        match bytes[index] {
            b'"' => return Some((value, index + 1)),
            b'\\' => {
                index += 1;
                match *bytes.get(index)? {
                    b'"' => value.push('"'),
                    b'\\' => value.push('\\'),
                    b'/' => value.push('/'),
                    b'b' => value.push('\u{0008}'),
                    b'f' => value.push('\u{000c}'),
                    b'n' => value.push('\n'),
                    b'r' => value.push('\r'),
                    b't' => value.push('\t'),
                    b'u' => {
                        let hex = input.get(index + 1..index + 5)?;
                        let code = u32::from_str_radix(hex, 16).ok()?;
                        value.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                        index += 4;
                    }
                    _ => return None,
                }
                index += 1;
            }
            _ => {
                let character = input[index..].chars().next()?;
                value.push(character);
                index += character.len_utf8();
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{json_string_array, rendered_diagnostics, select_wasm_artifact};

    #[test]
    fn selects_the_wasm_artifact_from_cargo_messages() {
        let messages = concat!(
            "{\"reason\":\"compiler-artifact\",\"manifest_path\":\"/deps/rediv/Cargo.toml\",\"filenames\":[\"/tmp/target/release/build/rediv/out/rediv.wasm\"]}\n",
            "{\"reason\":\"compiler-artifact\",\"manifest_path\":\"/work/my-app/Cargo.toml\",\"package_id\":\"path+file:///work/my-app#my-app@1.0.0\",\"filenames\":[\"/tmp/target/release/my_app.wasm\",\"/tmp/target/my_app.d\"]}\n"
        );
        let artifact = select_wasm_artifact(messages, std::path::Path::new("/work/my-app"), None)
            .expect("artifact");
        assert!(artifact.ends_with("my_app.wasm"));
        let artifact =
            select_wasm_artifact(messages, std::path::Path::new("/work"), Some("my-app"))
                .expect("named artifact");
        assert!(artifact.ends_with("my_app.wasm"));
    }

    #[test]
    fn decodes_escaped_paths_and_diagnostics() {
        let line = r#"{"filenames":["C:\\work\\my app.wasm"],"rendered":"error: bad\n  --> src/lib.rs:1:1\n"}"#;
        assert_eq!(
            json_string_array(line, "filenames"),
            vec![r"C:\work\my app.wasm".to_owned()]
        );
        assert!(rendered_diagnostics(line).contains("src/lib.rs:1:1"));
    }
}
