//! Pretty-printing a virtual tree and snapshot assertions.
//!
//! The serializer is deterministic: attributes are sorted by name,
//! classes and styles are merged into single `class`/`style`
//! attributes, and handlers render as `on:click="save"` (named) or
//! `on:click={handler}` (anonymous closure). The same tree always
//! produces the same string, which is what makes it snapshot-able.

use std::fmt::Write as _;
use std::path::PathBuf;

use crate::vnode::{VElement, VNode, normalize_space};

const VOID_TAGS: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];

/// Pretty-print a tree with two-space indentation.
///
/// ```rust
/// use rediv_testing::{el, pretty};
///
/// let tree = el("button").class("primary").child("Save").build();
/// assert_eq!(pretty(&tree), "<button class=\"primary\">Save</button>");
/// ```
pub fn pretty(node: &VNode) -> String {
    let mut out = String::new();
    write_node(node, 0, &mut out);
    while out.ends_with('\n') {
        out.pop();
    }
    out
}

/// Pretty-print a single element (same format as [`pretty`]).
pub fn pretty_element(element: &VElement) -> String {
    pretty(&VNode::Element(element.clone()))
}

fn indent(depth: usize) -> String {
    "  ".repeat(depth)
}

fn escape_text(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn escape_attr(text: &str) -> String {
    escape_text(text).replace('"', "&quot;")
}

fn open_tag(element: &VElement) -> String {
    // Merge classes/styles into attributes, then sort everything by
    // name so output does not depend on builder call order.
    let mut attrs: Vec<(String, String)> = element
        .attrs
        .iter()
        .filter(|(name, _)| {
            !name.eq_ignore_ascii_case("class") && !name.eq_ignore_ascii_case("style")
        })
        .cloned()
        .collect();
    let classes = element.all_classes();
    if !classes.is_empty() {
        attrs.push(("class".to_string(), classes.join(" ")));
    }
    let mut styles: Vec<(String, String)> = element.styles.clone();
    if let Some(raw) = element.attr("style") {
        for declaration in raw.split(';') {
            if let Some((key, value)) = declaration.split_once(':') {
                let key = key.trim().to_string();
                if !styles
                    .iter()
                    .any(|(seen, _)| seen.eq_ignore_ascii_case(&key))
                {
                    styles.push((key, value.trim().to_string()));
                }
            }
        }
    }
    if !styles.is_empty() {
        styles.sort_by(|a, b| a.0.cmp(&b.0));
        let joined = styles
            .iter()
            .map(|(key, value)| format!("{key}: {value}"))
            .collect::<Vec<_>>()
            .join("; ");
        attrs.push(("style".to_string(), joined));
    }
    if let Some(key) = &element.key {
        attrs.push(("key".to_string(), key.clone()));
    }
    attrs.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    attrs.dedup();

    let mut out = format!("<{}", element.tag);
    for (name, value) in &attrs {
        if value.is_empty() && is_boolean_attr(name) {
            let _ = write!(out, " {name}");
        } else {
            let _ = write!(out, " {name}=\"{}\"", escape_attr(value));
        }
    }
    let mut handlers: Vec<String> = element
        .events
        .iter()
        .map(|handler| match &handler.id {
            Some(id) => format!("on:{}=\"{}\"", handler.event, escape_attr(id)),
            None => format!("on:{}={{handler}}", handler.event),
        })
        .collect();
    handlers.sort();
    for handler in handlers {
        let _ = write!(out, " {handler}");
    }
    out
}

fn is_boolean_attr(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "disabled"
            | "checked"
            | "selected"
            | "readonly"
            | "required"
            | "hidden"
            | "multiple"
            | "autofocus"
            | "open"
    )
}

fn write_node(node: &VNode, depth: usize, out: &mut String) {
    match node {
        VNode::Empty => {
            let _ = writeln!(out, "{}<!-- empty -->", indent(depth));
        }
        VNode::Text(text) => {
            let normalized = normalize_space(text);
            if !normalized.is_empty() {
                let _ = writeln!(out, "{}{}", indent(depth), escape_text(&normalized));
            }
        }
        VNode::Fragment(children) => {
            let _ = writeln!(out, "{}<>", indent(depth));
            for child in children {
                write_node(child, depth + 1, out);
            }
            let _ = writeln!(out, "{}</>", indent(depth));
        }
        VNode::Element(element) => {
            let open = open_tag(element);
            let visible_children: Vec<&VNode> = element
                .children
                .iter()
                .filter(
                    |child| !matches!(child, VNode::Text(text) if normalize_space(text).is_empty()),
                )
                .collect();
            if VOID_TAGS.contains(&element.tag.as_str()) && visible_children.is_empty() {
                let _ = writeln!(out, "{}{open} />", indent(depth));
            } else if visible_children.is_empty() {
                let _ = writeln!(out, "{}{open}></{}>", indent(depth), element.tag);
            } else if visible_children.len() == 1 {
                if let VNode::Text(text) = visible_children[0] {
                    let _ = writeln!(
                        out,
                        "{}{open}>{}</{}>",
                        indent(depth),
                        escape_text(&normalize_space(text)),
                        element.tag
                    );
                    return;
                }
                let _ = writeln!(out, "{}{open}>", indent(depth));
                write_node(visible_children[0], depth + 1, out);
                let _ = writeln!(out, "{}</{}>", indent(depth), element.tag);
            } else {
                let _ = writeln!(out, "{}{open}>", indent(depth));
                for child in visible_children {
                    write_node(child, depth + 1, out);
                }
                let _ = writeln!(out, "{}</{}>", indent(depth), element.tag);
            }
        }
    }
}

/// A line diff between two snapshots: `-` lines are only in `expected`,
/// `+` lines only in `actual`, unmarked lines are shared context.
/// Returns an empty string when the inputs are identical.
pub fn line_diff(expected: &str, actual: &str) -> String {
    let expected_lines: Vec<&str> = expected.lines().collect();
    let actual_lines: Vec<&str> = actual.lines().collect();
    if expected_lines == actual_lines {
        return String::new();
    }
    // LCS table; snapshots in tests are small. Beyond the cap, fall
    // back to showing both sides whole rather than allocating hugely.
    if expected_lines.len() > 400 || actual_lines.len() > 400 {
        let mut out = String::from("--- expected\n");
        for line in &expected_lines {
            let _ = writeln!(out, "- {line}");
        }
        out.push_str("+++ actual\n");
        for line in &actual_lines {
            let _ = writeln!(out, "+ {line}");
        }
        return out.trim_end().to_string();
    }
    let rows = expected_lines.len();
    let cols = actual_lines.len();
    let mut lcs = vec![vec![0usize; cols + 1]; rows + 1];
    for i in (0..rows).rev() {
        for j in (0..cols).rev() {
            lcs[i][j] = if expected_lines[i] == actual_lines[j] {
                lcs[i + 1][j + 1] + 1
            } else {
                lcs[i + 1][j].max(lcs[i][j + 1])
            };
        }
    }
    let mut out = String::from("--- expected\n+++ actual\n");
    let (mut i, mut j) = (0, 0);
    while i < rows && j < cols {
        if expected_lines[i] == actual_lines[j] {
            let _ = writeln!(out, "  {}", expected_lines[i]);
            i += 1;
            j += 1;
        } else if lcs[i + 1][j] >= lcs[i][j + 1] {
            let _ = writeln!(out, "- {}", expected_lines[i]);
            i += 1;
        } else {
            let _ = writeln!(out, "+ {}", actual_lines[j]);
            j += 1;
        }
    }
    for line in &expected_lines[i..] {
        let _ = writeln!(out, "- {line}");
    }
    for line in &actual_lines[j..] {
        let _ = writeln!(out, "+ {line}");
    }
    out.trim_end().to_string()
}

/// Compare a tree against an expected snapshot string.
/// Returns `Err` with a line diff on mismatch.
pub fn check_snapshot(node: &VNode, expected: &str) -> Result<(), String> {
    let actual = pretty(node);
    let expected = expected.trim_matches('\n');
    if actual == expected {
        Ok(())
    } else {
        Err(format!(
            "snapshot mismatch:\n{}",
            line_diff(expected, &actual)
        ))
    }
}

/// Panicking form of [`check_snapshot`].
///
/// ```rust
/// use rediv_testing::{assert_snapshot, el};
///
/// let tree = el("p").child("Hello").build();
/// assert_snapshot(&tree, "<p>Hello</p>");
/// ```
pub fn assert_snapshot(node: &VNode, expected: &str) {
    if let Err(message) = check_snapshot(node, expected) {
        panic!("{message}");
    }
}

/// Directory file snapshots live in: `$REDIV_SNAPSHOT_DIR`, or
/// `tests/snapshots` relative to the current directory.
pub fn snapshot_dir() -> PathBuf {
    std::env::var_os("REDIV_SNAPSHOT_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("tests").join("snapshots"))
}

fn snapshot_path(name: &str) -> PathBuf {
    let safe: String = name
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.') {
                ch
            } else {
                '_'
            }
        })
        .collect();
    snapshot_dir().join(format!("{safe}.snap"))
}

/// Whether snapshot update mode is on (`REDIV_UPDATE_SNAPSHOTS=1`).
pub fn update_snapshots_enabled() -> bool {
    matches!(
        std::env::var("REDIV_UPDATE_SNAPSHOTS").as_deref(),
        Ok("1") | Ok("true") | Ok("always")
    )
}

/// Compare a tree against the file snapshot `name` in [`snapshot_dir`].
///
/// Behaviour, in order:
/// - update mode (`REDIV_UPDATE_SNAPSHOTS=1`): write the file, pass;
/// - file missing: write it and pass (review the new file before
///   committing — a missing snapshot in CI usually means it was never
///   committed);
/// - file present: compare, `Err` with a line diff on mismatch.
pub fn check_snapshot_file(name: &str, node: &VNode) -> Result<(), String> {
    let path = snapshot_path(name);
    let actual = pretty(node);
    if update_snapshots_enabled() || !path.exists() {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
        }
        std::fs::write(&path, format!("{actual}\n"))
            .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
        return Ok(());
    }
    let expected = std::fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    check_snapshot(node, &expected)
        .map_err(|message| format!("{} ({})\n{message}", name, path.display()))
}

/// Panicking form of [`check_snapshot_file`].
pub fn assert_snapshot_file(name: &str, node: &VNode) {
    if let Err(message) = check_snapshot_file(name, node) {
        panic!("{message}");
    }
}
