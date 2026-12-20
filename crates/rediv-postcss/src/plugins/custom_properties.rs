//! Resolve `var(--name)` against `:root` custom properties, like
//! postcss-custom-properties.
//!
//! Definitions are collected from `:root` and `html` rules. References
//! with a fallback use it when the property is unknown; unknown references
//! without a fallback are left in place with a warning, and reference
//! cycles are reported instead of looping.
//!
//! With `preserve(false)` (the default) the definitions are removed after
//! resolving, like the PostCSS plugin; `preserve(true)` keeps them so
//! runtime theming still works and only adds fallbacks' resolution.

use std::collections::HashMap;

use crate::ast::{Node, Stylesheet, split_top_level};
use crate::error::Error;
use crate::plugin::{Context, Plugin};

#[derive(Debug, Clone, Copy, Default)]
pub struct CustomPropertiesPlugin {
    preserve: bool,
}

impl CustomPropertiesPlugin {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn preserve(mut self, preserve: bool) -> Self {
        self.preserve = preserve;
        self
    }
}

impl Plugin for CustomPropertiesPlugin {
    fn name(&self) -> &str {
        "rediv-postcss-custom-properties"
    }

    fn process(&self, sheet: &mut Stylesheet, ctx: &mut Context) -> Result<(), Error> {
        let mut definitions: HashMap<String, String> = HashMap::new();
        for node in &sheet.nodes {
            if let Node::Rule(rule) = node {
                if rule.selectors().iter().any(|s| s == ":root" || s == "html") {
                    for child in &rule.children {
                        if let Node::Declaration(decl) = child {
                            if decl.prop.starts_with("--") {
                                definitions.insert(decl.prop.clone(), decl.value.clone());
                            }
                        }
                    }
                }
            }
        }
        if definitions.is_empty() {
            return Ok(());
        }

        let plugin = self.name().to_string();
        let mut warnings: Vec<(String, usize, usize)> = Vec::new();
        sheet.walk_declarations_mut(&mut |decl| {
            if decl.value.contains("var(") {
                decl.value =
                    resolve_value(&decl.value, &definitions, &mut Vec::new(), &mut |message| {
                        warnings.push((message, decl.line, decl.column))
                    });
            }
        });
        for (message, line, column) in warnings {
            ctx.warn(&plugin, message, line, column);
        }

        if !self.preserve {
            for node in &mut sheet.nodes {
                if let Node::Rule(rule) = node {
                    if rule.selectors().iter().any(|s| s == ":root" || s == "html") {
                        rule.children.retain(|child| {
                            !matches!(child, Node::Declaration(d) if d.prop.starts_with("--"))
                        });
                    }
                }
            }
            sheet
                .nodes
                .retain(|node| !matches!(node, Node::Rule(rule) if rule.children.is_empty()));
        }
        Ok(())
    }
}

fn resolve_value(
    value: &str,
    definitions: &HashMap<String, String>,
    stack: &mut Vec<String>,
    warn: &mut impl FnMut(String),
) -> String {
    let mut out = String::with_capacity(value.len());
    let mut rest = value;
    while let Some(idx) = find_var(rest) {
        out.push_str(&rest[..idx]);
        let after = &rest[idx + 4..]; // past "var("
        let Some(close) = matching_paren(after) else {
            out.push_str(&rest[idx..]);
            return out;
        };
        let inner = &after[..close];
        let parts = split_top_level(inner, ',');
        let name = parts[0].trim();
        let fallback = if parts.len() > 1 {
            Some(parts[1..].join(",").trim().to_string())
        } else {
            None
        };

        if stack.iter().any(|n| n == name) {
            warn(format!("custom property cycle involving {name}"));
            out.push_str(&rest[idx..idx + 4 + close + 1]);
        } else if let Some(definition) = definitions.get(name) {
            stack.push(name.to_string());
            let resolved = resolve_value(definition, definitions, stack, warn);
            stack.pop();
            out.push_str(&resolved);
        } else if let Some(fallback) = fallback {
            out.push_str(&resolve_value(&fallback, definitions, stack, warn));
        } else {
            warn(format!("unknown custom property {name}"));
            out.push_str(&rest[idx..idx + 4 + close + 1]);
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    out
}

/// Index of the next `var(` outside strings.
fn find_var(value: &str) -> Option<usize> {
    let bytes = value.as_bytes();
    let mut quote: Option<u8> = None;
    let mut i = 0;
    while i < bytes.len() {
        match quote {
            Some(q) => {
                if bytes[i] == b'\\' {
                    i += 1;
                } else if bytes[i] == q {
                    quote = None;
                }
            }
            None => {
                if bytes[i] == b'"' || bytes[i] == b'\'' {
                    quote = Some(bytes[i]);
                } else if value[i..].starts_with("var(") && (i == 0 || !is_ident_byte(bytes[i - 1]))
                {
                    return Some(i);
                }
            }
        }
        i += 1;
    }
    None
}

/// Index of the `)` matching an already-consumed `(`.
fn matching_paren(input: &str) -> Option<usize> {
    let mut depth = 1i32;
    let mut quote: Option<char> = None;
    for (i, ch) in input.char_indices() {
        match quote {
            Some(q) => {
                if ch == q {
                    quote = None;
                }
            }
            None => match ch {
                '"' | '\'' => quote = Some(ch),
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(i);
                    }
                }
                _ => {}
            },
        }
    }
    None
}

fn is_ident_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_'
}
