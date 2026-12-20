//! Flatten nested rules, like postcss-nested / native CSS nesting.
//!
//! ```css
//! .card { color: red; &:hover { color: blue; } .title { font-weight: 700; } }
//! ```
//! becomes `.card {…}`, `.card:hover {…}` and `.card .title {…}`.
//! `@media`/`@supports`/`@layer`/`@container` inside a rule bubble out
//! with the parent selector inside them. `@keyframes` bodies are left
//! alone — their inner selectors are keyframe stops, not nesting.

use crate::ast::{AtRule, Node, Rule, Stylesheet, split_top_level};
use crate::error::Error;
use crate::plugin::{Context, Plugin};

#[derive(Debug, Clone, Copy, Default)]
pub struct NestingPlugin;

impl NestingPlugin {
    pub fn new() -> Self {
        Self
    }
}

impl Plugin for NestingPlugin {
    fn name(&self) -> &str {
        "rediv-postcss-nesting"
    }

    fn process(&self, sheet: &mut Stylesheet, ctx: &mut Context) -> Result<(), Error> {
        sheet.nodes = flatten(std::mem::take(&mut sheet.nodes), None, ctx, self.name());
        Ok(())
    }
}

const BUBBLING: [&str; 5] = ["media", "supports", "layer", "container", "scope"];

fn flatten(
    nodes: Vec<Node>,
    parents: Option<&[String]>,
    ctx: &mut Context,
    plugin: &str,
) -> Vec<Node> {
    let mut out = Vec::new();
    // Declarations directly inside a bubbled at-rule belong to the parent
    // selector: `.a { @media … { color: red; } }`.
    let mut pending: Vec<Node> = Vec::new();
    let flush = |pending: &mut Vec<Node>, out: &mut Vec<Node>| {
        if let Some(parents) = parents {
            if !pending.is_empty() {
                out.push(Node::Rule(Rule::new(
                    parents.join(", "),
                    std::mem::take(pending),
                )));
            }
        }
    };
    for node in nodes {
        match node {
            Node::Rule(rule) => {
                flush(&mut pending, &mut out);
                out.extend(flatten_rule(rule, parents, ctx, plugin));
            }
            Node::AtRule(at) => {
                flush(&mut pending, &mut out);
                out.extend(flatten_at_rule(at, parents, ctx, plugin));
            }
            other => {
                if parents.is_some() {
                    pending.push(other);
                } else {
                    out.push(other);
                }
            }
        }
    }
    flush(&mut pending, &mut out);
    out
}

fn flatten_rule(
    rule: Rule,
    parents: Option<&[String]>,
    ctx: &mut Context,
    plugin: &str,
) -> Vec<Node> {
    let own = rule.selectors();
    let combined = match parents {
        None => {
            if own.iter().any(|s| s.contains('&')) {
                ctx.warn(
                    plugin,
                    "& used outside a nested rule",
                    rule.line,
                    rule.column,
                );
            }
            own
        }
        Some(parents) => combine(parents, &own),
    };

    let mut out = Vec::new();
    let mut pending: Vec<Node> = Vec::new();
    let flush = |pending: &mut Vec<Node>, out: &mut Vec<Node>| {
        if !pending.is_empty() {
            out.push(Node::Rule(Rule {
                selector: combined.join(", "),
                children: std::mem::take(pending),
                line: rule.line,
                column: rule.column,
            }));
        }
    };

    for child in rule.children {
        match child {
            Node::Declaration(_) | Node::Comment(_) => pending.push(child),
            nested => {
                flush(&mut pending, &mut out);
                out.extend(flatten(vec![nested], Some(&combined), ctx, plugin));
            }
        }
    }
    flush(&mut pending, &mut out);
    out
}

fn flatten_at_rule(
    at: AtRule,
    parents: Option<&[String]>,
    ctx: &mut Context,
    plugin: &str,
) -> Vec<Node> {
    let Some(children) = at.children else {
        return vec![Node::AtRule(at)];
    };
    if at.name.ends_with("keyframes") {
        // Keyframe stops (from/to/50%) are not nested selectors.
        return vec![Node::AtRule(AtRule {
            children: Some(children),
            ..at
        })];
    }
    match parents {
        // Inside a rule: bubble the at-rule out, parent selector inside.
        Some(parents) if BUBBLING.contains(&at.name.as_str()) => {
            let inner = flatten(children, Some(parents), ctx, plugin);
            vec![Node::AtRule(AtRule {
                children: Some(inner),
                ..at
            })]
        }
        // At the top level (or a non-bubbling at-rule): flatten inside it.
        _ => {
            let inner = flatten(children, parents, ctx, plugin);
            vec![Node::AtRule(AtRule {
                children: Some(inner),
                ..at
            })]
        }
    }
}

fn combine(parents: &[String], children: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for parent in parents {
        for child in children {
            out.push(combine_one(parent, child));
        }
    }
    out
}

fn combine_one(parent: &str, child: &str) -> String {
    let child = child.trim();
    if child.contains('&') {
        return child.replace('&', parent);
    }
    // `:hover`, `::before`, `[disabled]` attach to the parent; combinators
    // and plain selectors are descendants.
    if child.starts_with(':') || child.starts_with('[') {
        format!("{parent}{child}")
    } else {
        format!("{parent} {child}")
    }
}

/// Split a selector list on top-level commas (used by other plugins).
pub(crate) fn selector_list(selector: &str) -> Vec<String> {
    split_top_level(selector, ',')
        .into_iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}
