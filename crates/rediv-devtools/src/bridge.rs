//! Rediv runtime integration (wasm32 + `rediv` feature).
//!
//! Converts runtime [`Node`] trees into inspectable
//! [`NodeSnapshot`]s / [`ComponentTree`]s, mirrors reports and log
//! entries to the browser console through the runtime's own logging,
//! and builds an overlay [`Node`] the app can render next to its UI.
//!
//! Honest limits: this is compile-checked against the runtime, not a
//! browser extension and not a live inspector — nothing here hooks
//! the render loop, so the app decides when to snapshot a tree or
//! re-render the overlay. Timestamps are still injected by the
//! caller (this crate has no clock dependency); pass
//! `performance.now()` readings from the app.

use rediv::runtime::log;
use rediv::runtime::node::Node;
use rediv::runtime::{el, text};

use crate::log::{LogEntry, LogLevel};
use crate::report::Devtools;
use crate::snapshot::Snapshot;
use crate::tree::{ComponentTree, NodeSnapshot};

/// Convert a runtime [`Node`] into an inspectable [`NodeSnapshot`].
///
/// Elements keep their tag, key, attributes, classes, inline styles
/// and event-handler names (as `on:<event>` attributes); text nodes
/// keep their content as the label; fragments/keyed/style/empty
/// nodes keep their kind so the shape of the tree stays visible.
pub fn inspect_node(node: &Node) -> NodeSnapshot {
    match node {
        Node::Empty => NodeSnapshot::new("empty", "(empty)"),
        Node::Text(content) => NodeSnapshot::new("text", content.clone()),
        Node::Style(css) => NodeSnapshot::new("style", preview(css)),
        Node::Script(code) => NodeSnapshot::new("script", preview(code)),
        Node::Fragment(children) => {
            let mut snapshot = NodeSnapshot::new("fragment", "(fragment)");
            snapshot.children = children.iter().map(inspect_node).collect();
            snapshot
        }
        Node::Keyed { key, node } => {
            let mut snapshot = inspect_node(node);
            if snapshot.key.is_none() {
                snapshot.key = Some(key.clone());
            }
            snapshot
        }
        Node::Element(element) => {
            let mut attributes = Snapshot::new();
            for (name, value) in &element.attrs {
                attributes.set(name.clone(), value.clone());
            }
            if !element.classes.is_empty() {
                attributes.set("class", element.classes.join(" "));
            }
            for (name, value) in &element.styles {
                attributes.set(format!("style:{name}"), value.clone());
            }
            for handler in &element.events {
                attributes.set(format!("on:{}", handler.name), "handler");
            }
            if element.inner_html.is_some() {
                attributes.set("inner_html", "(set)");
            }
            let mut snapshot =
                NodeSnapshot::new("element", element.tag.clone()).with_attributes(attributes);
            if let Some(key) = &element.key {
                snapshot = snapshot.with_key(key.clone());
            }
            snapshot.children = element.children.iter().map(inspect_node).collect();
            snapshot
        }
    }
}

/// Convert a runtime [`Node`] straight into a [`ComponentTree`]
/// (ids assigned in pre-order), ready for search and key warnings.
pub fn component_tree_from_node(node: &Node) -> ComponentTree {
    inspect_node(node).to_component_tree()
}

/// Mirror one log entry to the browser console at the matching
/// severity, via the runtime's logging functions.
pub fn log_entry_to_console(entry: &LogEntry) {
    match entry.level {
        LogLevel::Debug | LogLevel::Info => log::log(&entry.format()),
        LogLevel::Warn => log::warn(&entry.format()),
        LogLevel::Error => log::error(&entry.format()),
    }
}

/// Dump the session's plain-text report to the browser console.
pub fn console_report(session: &Devtools) {
    log::log(&session.report_text());
}

/// Dump the global session's plain-text report to the browser
/// console.
pub fn console_global_report() {
    crate::global::with(console_report);
}

/// Build the overlay panel as a runtime [`Node`] (a `div` whose
/// `inner_html` is [`Devtools::overlay_html`]). Render it alongside
/// the app root and re-render it when fresh data should show; it is
/// a static snapshot, not a live-updating panel.
pub fn overlay_node(session: &Devtools) -> Node {
    el("div")
        .attr("data-rediv-devtools", "overlay")
        .inner_html(session.overlay_html())
        .build()
}

/// Overlay [`Node`] for the global session. See [`overlay_node`].
pub fn global_overlay_node() -> Node {
    crate::global::with(overlay_node)
}

/// A small text node with the session's headline numbers, for a
/// corner badge: `devtools: 12 components · 34 renders · 2 warnings`.
pub fn summary_badge_node(session: &Devtools) -> Node {
    let summary = session.summary();
    el("div")
        .class("rediv-devtools-badge")
        .child(text(format!(
            "devtools: {} components · {} renders · {} warnings",
            summary.components,
            summary.renders,
            summary.tree_warnings + summary.budget_warnings + summary.warnings_and_errors,
        )))
        .build()
}

/// The first 60 characters of inline CSS or JavaScript, for a label.
fn preview(source: &str) -> String {
    if source.chars().count() > 60 {
        format!("{}…", source.chars().take(60).collect::<String>())
    } else {
        source.to_string()
    }
}
