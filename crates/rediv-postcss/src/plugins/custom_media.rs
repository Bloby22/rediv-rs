//! `@custom-media` queries, like postcss-custom-media.
//!
//! ```css
//! @custom-media --small (max-width: 600px);
//! @media (--small) { .a { display: none; } }
//! ```
//! The definition is removed and every `@media (--small)` is replaced with
//! the defined query. Definitions may appear after their uses.

use std::collections::HashMap;

use crate::ast::{Node, Stylesheet};
use crate::error::Error;
use crate::plugin::{Context, Plugin};

#[derive(Debug, Clone, Copy, Default)]
pub struct CustomMediaPlugin;

impl CustomMediaPlugin {
    pub fn new() -> Self {
        Self
    }
}

impl Plugin for CustomMediaPlugin {
    fn name(&self) -> &str {
        "rediv-postcss-custom-media"
    }

    fn process(&self, sheet: &mut Stylesheet, ctx: &mut Context) -> Result<(), Error> {
        let mut definitions: HashMap<String, String> = HashMap::new();
        sheet.nodes.retain(|node| {
            if let Node::AtRule(at) = node {
                if at.name == "custom-media" && at.children.is_none() {
                    if let Some((name, query)) = at.params.split_once(char::is_whitespace) {
                        definitions.insert(name.trim().to_string(), query.trim().to_string());
                        return false;
                    }
                }
            }
            true
        });

        let plugin = self.name().to_string();
        let mut warnings = Vec::new();
        sheet.walk_mut(&mut |node| {
            if let Node::AtRule(at) = node {
                if at.name == "media" {
                    at.params = replace_queries(&at.params, &definitions, &mut |name| {
                        warnings.push((name.to_string(), at.line, at.column));
                    });
                }
            }
        });
        for (name, line, column) in warnings {
            ctx.warn(
                &plugin,
                format!("unknown custom media query {name}"),
                line,
                column,
            );
        }
        Ok(())
    }
}

fn replace_queries(
    params: &str,
    definitions: &HashMap<String, String>,
    unknown: &mut impl FnMut(&str),
) -> String {
    let mut out = String::with_capacity(params.len());
    let bytes = params.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        // Look for (--name) or a bare --name.
        if params[i..].starts_with("(--") {
            if let Some(close) = params[i..].find(')') {
                let name = params[i + 1..i + close].trim();
                match definitions.get(name) {
                    Some(query) => {
                        out.push_str(query);
                        i += close + 1;
                        continue;
                    }
                    None => unknown(name),
                }
            }
        } else if params[i..].starts_with("--") && (i == 0 || !is_ident_byte(bytes[i - 1])) {
            let end = params[i..]
                .find(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_'))
                .map(|e| i + e)
                .unwrap_or(params.len());
            let name = &params[i..end];
            if let Some(query) = definitions.get(name) {
                out.push_str(query);
                i = end;
                continue;
            }
        }
        let len = utf8_len(bytes[i]);
        out.push_str(&params[i..i + len]);
        i += len;
    }
    out
}

fn is_ident_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_'
}

fn utf8_len(first: u8) -> usize {
    if first < 0x80 {
        1
    } else if first >> 5 == 0b110 {
        2
    } else if first >> 4 == 0b1110 {
        3
    } else {
        4
    }
}
