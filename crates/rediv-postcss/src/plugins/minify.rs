//! Minify, like cssnano's safe transforms: drop comments and empty rules,
//! shorten hex colours, strip zero length units and leading zeroes, and
//! collapse `margin`/`padding` shorthands. Also switches the printer to
//! minified output.

use crate::ast::{Node, Stylesheet, split_top_level};
use crate::error::Error;
use crate::plugin::{Context, Plugin};

#[derive(Debug, Clone, Copy, Default)]
pub struct MinifyPlugin;

impl MinifyPlugin {
    pub fn new() -> Self {
        Self
    }
}

impl Plugin for MinifyPlugin {
    fn name(&self) -> &str {
        "rediv-postcss-minify"
    }

    fn process(&self, sheet: &mut Stylesheet, ctx: &mut Context) -> Result<(), Error> {
        ctx.options.minify = true;
        sheet.nodes = minify_nodes(std::mem::take(&mut sheet.nodes));
        sheet.walk_declarations_mut(&mut |decl| {
            decl.value = minify_value(&decl.prop, &decl.value);
        });
        Ok(())
    }
}

fn minify_nodes(nodes: Vec<Node>) -> Vec<Node> {
    let mut out = Vec::new();
    for node in nodes {
        match node {
            Node::Comment(_) => {}
            Node::Rule(mut rule) => {
                rule.children = minify_nodes(rule.children);
                if !rule.children.is_empty() {
                    out.push(Node::Rule(rule));
                }
            }
            Node::AtRule(mut at) => {
                if let Some(children) = at.children.take() {
                    let children = minify_nodes(children);
                    if children.is_empty() && at.name != "charset" {
                        continue;
                    }
                    at.children = Some(children);
                }
                out.push(Node::AtRule(at));
            }
            other => out.push(other),
        }
    }
    out
}

const LENGTH_UNITS: [&str; 14] = [
    "px", "em", "rem", "vw", "vh", "vmin", "vmax", "cm", "mm", "in", "pt", "pc", "ch", "ex",
];

fn minify_value(prop: &str, value: &str) -> String {
    // Strings and `url()` are data, not CSS tokens: set them aside so no
    // rewrite below can change them.
    let (mut value, protected) = mask_literals(value);
    value = shorten_hex(&value);
    value = shorten_color_keywords(&value);
    // A unitless zero is invalid inside math functions, and a custom
    // property may be substituted into one.
    let in_math = ["calc(", "min(", "max(", "clamp("]
        .iter()
        .any(|name| value.to_ascii_lowercase().contains(name));
    if !in_math && !prop.starts_with("--") {
        value = strip_zero_units(&value);
    }
    value = strip_leading_zero(&value);
    if prop == "font-weight" {
        value = match value.as_str() {
            "bold" => "700".to_string(),
            "normal" => "400".to_string(),
            _ => value,
        };
    }
    if matches!(prop, "margin" | "padding" | "inset" | "border-radius") {
        value = collapse_shorthand(&value);
    }
    unmask_literals(&value, &protected)
}

/// Stands in for a masked literal. CSS input never carries NUL.
const MASK: char = '\0';

/// Replace every quoted string and `url(...)` with [`MASK`], returning the
/// masked text and the literals in order of appearance.
fn mask_literals(value: &str) -> (String, Vec<&str>) {
    let mut masked = String::with_capacity(value.len());
    let mut literals = Vec::new();
    let mut i = 0;
    while let Some(ch) = value[i..].chars().next() {
        let rest = &value[i..];
        let length = if ch == '"' || ch == '\'' {
            Some(literal_length(rest, 1, ch))
        } else if rest
            .get(..4)
            .is_some_and(|head| head.eq_ignore_ascii_case("url("))
        {
            Some(literal_length(rest, 4, ')'))
        } else {
            None
        };
        match length {
            Some(length) => {
                literals.push(&rest[..length]);
                masked.push(MASK);
                i += length;
            }
            None => {
                masked.push(ch);
                i += ch.len_utf8();
            }
        }
    }
    (masked, literals)
}

/// Bytes up to and including the first unescaped `end` at or after `from`,
/// skipping over quoted text inside `url(...)`.
fn literal_length(text: &str, from: usize, end: char) -> usize {
    let mut escaped = false;
    let mut quote = None;
    for (index, ch) in text[from..].char_indices() {
        if escaped {
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if let Some(open) = quote {
            if ch == open {
                quote = None;
            }
        } else if ch == end {
            return from + index + ch.len_utf8();
        } else if ch == '"' || ch == '\'' {
            quote = Some(ch);
        }
    }
    text.len()
}

fn unmask_literals(masked: &str, literals: &[&str]) -> String {
    let mut literals = literals.iter();
    let mut out = String::with_capacity(masked.len());
    for ch in masked.chars() {
        match ch {
            MASK => out.push_str(literals.next().copied().unwrap_or_default()),
            _ => out.push(ch),
        }
    }
    out
}

fn shorten_hex(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let bytes = value.as_bytes();
    let mut i = 0;
    let mut quote: Option<u8> = None;
    while i < bytes.len() {
        if let Some(q) = quote {
            let len = utf8_len(bytes[i]);
            out.push_str(&value[i..i + len]);
            if bytes[i] == q {
                quote = None;
            }
            i += len;
            continue;
        }
        if bytes[i] == b'"' || bytes[i] == b'\'' {
            quote = Some(bytes[i]);
            out.push(bytes[i] as char);
            i += 1;
            continue;
        }
        if bytes[i] == b'#' {
            let start = i + 1;
            let mut end = start;
            while end < bytes.len() && bytes[end].is_ascii_hexdigit() {
                end += 1;
            }
            let hex = &value[start..end];
            let shortened = match hex.len() {
                6 if hex.as_bytes()[0] == hex.as_bytes()[1]
                    && hex.as_bytes()[2] == hex.as_bytes()[3]
                    && hex.as_bytes()[4] == hex.as_bytes()[5] =>
                {
                    Some(format!("#{}{}{}", &hex[0..1], &hex[2..3], &hex[4..5]))
                }
                8 if hex.as_bytes()[0] == hex.as_bytes()[1]
                    && hex.as_bytes()[2] == hex.as_bytes()[3]
                    && hex.as_bytes()[4] == hex.as_bytes()[5]
                    && hex.as_bytes()[6] == hex.as_bytes()[7] =>
                {
                    Some(format!(
                        "#{}{}{}{}",
                        &hex[0..1],
                        &hex[2..3],
                        &hex[4..5],
                        &hex[6..7]
                    ))
                }
                _ => None,
            };
            match shortened {
                Some(short) => out.push_str(&short.to_ascii_lowercase()),
                None => out.push_str(&value[i..end]),
            }
            i = end;
            continue;
        }
        // Copy one UTF-8 char.
        let len = utf8_len(bytes[i]);
        out.push_str(&value[i..i + len]);
        i += len;
    }
    out
}

fn strip_zero_units(value: &str) -> String {
    let mut out = value.to_string();
    for unit in LENGTH_UNITS {
        for zero in ["0", "0.0", "0.00"] {
            let needle = format!("{zero}{unit}");
            // Only as a whole token: preceded by space/comma/paren/start
            // and followed by space/comma/paren/end.
            let mut result = String::with_capacity(out.len());
            let mut rest = out.as_str();
            while let Some(idx) = rest.find(&needle) {
                let before_ok =
                    idx == 0 || matches!(rest.as_bytes()[idx - 1], b' ' | b',' | b'(' | b':');
                let after = idx + needle.len();
                let after_ok = after == rest.len()
                    || matches!(rest.as_bytes()[after], b' ' | b',' | b')' | b';');
                result.push_str(&rest[..idx]);
                if before_ok && after_ok {
                    result.push('0');
                } else {
                    result.push_str(&needle);
                }
                rest = &rest[after..];
            }
            result.push_str(rest);
            out = result;
        }
    }
    out
}

fn strip_leading_zero(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let bytes = value.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'0'
            && bytes.get(i + 1) == Some(&b'.')
            && bytes.get(i + 2).is_some_and(u8::is_ascii_digit)
            && (i == 0 || !bytes[i - 1].is_ascii_digit())
        {
            i += 1; // skip the 0, keep .5
            continue;
        }
        let len = utf8_len(bytes[i]);
        out.push_str(&value[i..i + len]);
        i += len;
    }
    out
}

fn collapse_shorthand(value: &str) -> String {
    let parts: Vec<&str> = split_top_level(value, ' ')
        .into_iter()
        .flat_map(|p| p.split_whitespace())
        .collect();
    match parts.len() {
        4 if parts[3] == parts[1] => collapse_shorthand(&parts[..3].join(" ")),
        3 if parts[2] == parts[0] => collapse_shorthand(&parts[..2].join(" ")),
        2 if parts[1] == parts[0] => parts[0].to_string(),
        _ => value.to_string(),
    }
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

fn shorten_color_keywords(value: &str) -> String {
    const KEYWORDS: [(&str, &str); 7] = [
        ("white", "#fff"),
        ("black", "#000"),
        ("yellow", "#ff0"),
        ("fuchsia", "#f0f"),
        ("magenta", "#f0f"),
        ("aqua", "#0ff"),
        ("cyan", "#0ff"),
    ];
    value
        .split(' ')
        .map(|token| {
            KEYWORDS
                .iter()
                .find(|(name, _)| token.eq_ignore_ascii_case(name))
                .map_or(token, |(_, short)| short)
        })
        .collect::<Vec<_>>()
        .join(" ")
}
