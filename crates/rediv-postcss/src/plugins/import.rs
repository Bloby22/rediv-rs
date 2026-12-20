//! Inline `@import`, like postcss-import.
//!
//! Sources come from an in-memory map instead of the filesystem, so the
//! same code runs at build time and on wasm32:
//!
//! ```
//! use rediv_postcss::{ImportPlugin, Processor};
//!
//! let imports = ImportPlugin::new().add("reset.css", "* { margin: 0; }");
//! let out = Processor::new().use_plugin(imports)
//!     .process("@import \"reset.css\"; .a { color: red; }").unwrap();
//! assert!(out.css.contains("margin: 0"));
//! ```
//!
//! Relative paths resolve against the importing file, cycles are reported
//! and skipped, `@import "x.css" screen;` wraps the inlined rules in
//! `@media screen`, and external (`http…`) imports are left untouched.

use std::collections::HashMap;

use crate::ast::{AtRule, Node, Stylesheet};
use crate::error::Error;
use crate::parser::parse;
use crate::plugin::{Context, Plugin};

#[derive(Debug, Clone, Default)]
pub struct ImportPlugin {
    sources: HashMap<String, String>,
    strict: bool,
}

impl ImportPlugin {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(mut self, path: impl Into<String>, css: impl Into<String>) -> Self {
        self.sources
            .insert(normalize_path(&path.into()), css.into());
        self
    }

    pub fn from_pairs<'a>(pairs: impl IntoIterator<Item = (&'a str, &'a str)>) -> Self {
        let mut plugin = Self::new();
        for (path, css) in pairs {
            plugin = plugin.add(path, css);
        }
        plugin
    }

    /// Missing imports become errors instead of warnings.
    pub fn strict(mut self, strict: bool) -> Self {
        self.strict = strict;
        self
    }
}

impl Plugin for ImportPlugin {
    fn name(&self) -> &str {
        "rediv-postcss-import"
    }

    fn process(&self, sheet: &mut Stylesheet, ctx: &mut Context) -> Result<(), Error> {
        sheet.nodes = self.inline(std::mem::take(&mut sheet.nodes), "", &mut Vec::new(), ctx)?;
        Ok(())
    }
}

impl ImportPlugin {
    fn inline(
        &self,
        nodes: Vec<Node>,
        base: &str,
        stack: &mut Vec<String>,
        ctx: &mut Context,
    ) -> Result<Vec<Node>, Error> {
        let mut out = Vec::new();
        for node in nodes {
            let Node::AtRule(at) = &node else {
                out.push(node);
                continue;
            };
            if at.name != "import" || at.children.is_some() {
                out.push(node);
                continue;
            }
            let Some((target, media)) = parse_import_params(&at.params) else {
                ctx.warn(self.name(), "could not parse @import", at.line, at.column);
                out.push(node);
                continue;
            };
            if target.starts_with("http://")
                || target.starts_with("https://")
                || target.starts_with("//")
                || target.starts_with("data:")
            {
                out.push(node);
                continue;
            }
            let resolved = resolve(base, &target);
            if stack.contains(&resolved) {
                ctx.warn(
                    self.name(),
                    format!("circular @import of {resolved} skipped"),
                    at.line,
                    at.column,
                );
                continue;
            }
            let Some(source) = self.sources.get(&resolved) else {
                if self.strict {
                    return Err(Error::new(
                        format!("@import not found: {resolved}"),
                        at.line,
                        at.column,
                    ));
                }
                ctx.warn(
                    self.name(),
                    format!("@import not found: {resolved}"),
                    at.line,
                    at.column,
                );
                out.push(node);
                continue;
            };
            let parsed = parse(source)?;
            stack.push(resolved.clone());
            let inlined = self.inline(parsed.nodes, &resolved, stack, ctx)?;
            stack.pop();
            if media.is_empty() {
                out.extend(inlined);
            } else {
                out.push(Node::AtRule(AtRule::with_children("media", media, inlined)));
            }
        }
        Ok(out)
    }
}

/// `"path" media…`, `'path'`, `url(path)` or `url("path") supports(…)`.
fn parse_import_params(params: &str) -> Option<(String, String)> {
    let params = params.trim();
    if let Some(rest) = params.strip_prefix("url(") {
        let close = rest.find(')')?;
        let target = rest[..close]
            .trim()
            .trim_matches(|c| c == '"' || c == '\'')
            .to_string();
        return Some((target, rest[close + 1..].trim().to_string()));
    }
    let quote = params.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let rest = &params[quote.len_utf8()..];
    let close = rest.find(quote)?;
    Some((
        rest[..close].to_string(),
        rest[close + quote.len_utf8()..].trim().to_string(),
    ))
}

fn resolve(base: &str, target: &str) -> String {
    if target.starts_with('/') {
        return normalize_path(target);
    }
    match base.rfind('/') {
        Some(idx) => normalize_path(&format!("{}/{}", &base[..idx], target)),
        None => normalize_path(target),
    }
}

fn normalize_path(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    parts.join("/")
}
