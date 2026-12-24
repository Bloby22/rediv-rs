//! Limiting `<style scoped>` rules to the elements of one component.
//!
//! The component's elements carry a marker attribute, and each selector gets
//! `[marker]` added to its last compound selector: `.a > p:hover` becomes
//! `.a > p:hover[marker]`.

/// A marker attribute name that depends on the component and its CSS.
pub fn marker(component: &str, css: &[String]) -> String {
    // FNV-1a: stable across compiler versions, unlike the std hasher.
    let mut hash = 0x811c_9dc5_u32;
    for byte in component.bytes().chain(css.iter().flat_map(|c| c.bytes())) {
        hash = (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193);
    }
    format!("data-r-{hash:08x}")
}

/// Add `[marker]` to every selector in `css`.
pub fn scope(css: &str, marker: &str) -> Result<String, &'static str> {
    let css = strip_comments(css);
    rules(&css, marker, 0)
}

fn rules(css: &str, marker: &str, depth: usize) -> Result<String, &'static str> {
    if depth > 16 {
        return Err("CSS blocks nested too deeply");
    }
    let mut out = String::new();
    let mut rest = css;
    while let Some(end) = find_top(rest, &['{', ';', '}']) {
        let prelude = &rest[..end];
        match rest.as_bytes()[end] {
            b'}' => return Err("unexpected `}` in CSS"),
            b';' => {
                out.push_str(&rest[..=end]);
                rest = &rest[end + 1..];
                continue;
            }
            _ => {}
        }
        let after = &rest[end + 1..];
        let close = closing_brace(after).ok_or("unclosed `{` in CSS")?;
        let body = &after[..close];
        let head = prelude.trim_start();
        let space = &prelude[..prelude.len() - head.len()];
        out.push_str(space);
        if let Some(at_rule) = head.strip_prefix('@') {
            out.push_str(head);
            out.push('{');
            let name = at_rule
                .split(|c: char| !(c.is_ascii_alphabetic() || c == '-'))
                .next()
                .unwrap_or_default();
            // These hold rules; the others hold frames or declarations.
            if matches!(name, "media" | "supports" | "container" | "layer" | "scope") {
                out.push_str(&rules(body, marker, depth + 1)?);
            } else {
                out.push_str(body);
            }
        } else {
            out.push_str(&selectors(head, marker));
            out.push('{');
            out.push_str(body);
        }
        out.push('}');
        rest = &after[close + 1..];
    }
    if rest.trim_start().is_empty() {
        out.push_str(rest);
        Ok(out)
    } else {
        Err("CSS ends in the middle of a rule")
    }
}

fn selectors(list: &str, marker: &str) -> String {
    let mut parts = Vec::new();
    let mut rest = list;
    while let Some(comma) = find_top(rest, &[',']) {
        parts.push(selector(&rest[..comma], marker));
        rest = &rest[comma + 1..];
    }
    parts.push(selector(rest, marker));
    parts.join(",")
}

fn selector(selector: &str, marker: &str) -> String {
    let trimmed = selector.trim_end();
    // Where the last compound selector starts.
    let mut start = 0;
    while let Some(at) = find_top(&trimmed[start..], &[' ', '\n', '\t', '\r', '>', '+', '~']) {
        start += at + 1;
    }
    let compound = &trimmed[start..];
    // The marker goes before a pseudo-element, which has to stay last.
    let mut at = compound.len();
    let mut from = 0;
    while let Some(colon) = find_top(&compound[from..], &[':']) {
        let colon = from + colon;
        let name = &compound[colon + 1..];
        let legacy = ["before", "after", "first-line", "first-letter"];
        if name.starts_with(':') || legacy.contains(&name) {
            at = colon;
            break;
        }
        from = colon + 1;
    }
    let at = start + at;
    format!(
        "{}[{marker}]{}{}",
        &trimmed[..at],
        &trimmed[at..],
        &selector[trimmed.len()..]
    )
}

/// The first of `wanted` outside strings, escapes, `()` and `[]`.
fn find_top(css: &str, wanted: &[char]) -> Option<usize> {
    let mut depth = 0i32;
    let mut quote = None;
    let mut escaped = false;
    for (i, c) in css.char_indices() {
        if escaped {
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if let Some(q) = quote {
            if c == q {
                quote = None;
            }
        } else if depth == 0 && wanted.contains(&c) {
            return Some(i);
        } else {
            match c {
                '"' | '\'' => quote = Some(c),
                '(' | '[' => depth += 1,
                ')' | ']' => depth -= 1,
                _ => {}
            }
        }
    }
    None
}

/// The `}` that closes a block whose `{` was just before `css`.
fn closing_brace(css: &str) -> Option<usize> {
    let mut open = 0;
    let mut from = 0;
    loop {
        let at = from + find_top(&css[from..], &['{', '}'])?;
        if css.as_bytes()[at] == b'{' {
            open += 1;
        } else if open == 0 {
            return Some(at);
        } else {
            open -= 1;
        }
        from = at + 1;
    }
}

fn strip_comments(css: &str) -> String {
    let mut out = String::new();
    let mut chars = css.chars().peekable();
    let mut quote = None;
    while let Some(c) = chars.next() {
        if c == '\\' {
            out.push(c);
            out.extend(chars.next());
            continue;
        }
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if c == '"' || c == '\'' => quote = Some(c),
            None if c == '/' && chars.peek() == Some(&'*') => {
                chars.next();
                let mut star = false;
                for next in chars.by_ref() {
                    if star && next == '/' {
                        break;
                    }
                    star = next == '*';
                }
                out.push(' ');
                continue;
            }
            None => {}
        }
        out.push(c);
    }
    out
}
