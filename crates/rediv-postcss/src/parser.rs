//! A CSS parser producing the [`Stylesheet`] tree.
//!
//! Handles nested rules, at-rules with and without blocks, declarations,
//! comments, strings, escapes and parenthesised values. It is a tolerant
//! structural parser, not a full CSS Syntax Level 3 implementation: it
//! does not validate property names or values, which is what lets plugins
//! work with future or vendor syntax.

use crate::ast::{AtRule, Comment, Declaration, Node, Rule, Stylesheet};
use crate::error::Error;

/// Parse CSS into a [`Stylesheet`].
pub fn parse(css: &str) -> Result<Stylesheet, Error> {
    let mut parser = Parser {
        input: css,
        bytes: css.as_bytes(),
        pos: 0,
    };
    let nodes = parser.parse_nodes(false)?;
    Ok(Stylesheet::new(nodes))
}

struct Parser<'a> {
    input: &'a str,
    bytes: &'a [u8],
    pos: usize,
}

impl Parser<'_> {
    fn error(&self, pos: usize, message: impl Into<String>) -> Error {
        let (line, column) = line_column(self.input, pos);
        Error::new(message, line, column)
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn parse_nodes(&mut self, in_block: bool) -> Result<Vec<Node>, Error> {
        let mut nodes = Vec::new();
        loop {
            self.skip_whitespace();
            match self.peek() {
                None => {
                    if in_block {
                        return Err(self.error(self.pos, "unexpected end of input, expected }"));
                    }
                    return Ok(nodes);
                }
                Some(b'}') => {
                    if !in_block {
                        return Err(self.error(self.pos, "unexpected }"));
                    }
                    self.pos += 1;
                    return Ok(nodes);
                }
                Some(b';') => {
                    // Stray semicolon between rules; CSS ignores it.
                    self.pos += 1;
                }
                Some(b'/') if self.bytes.get(self.pos + 1) == Some(&b'*') => {
                    nodes.push(Node::Comment(self.parse_comment()?));
                }
                Some(_) => {
                    if let Some(node) = self.parse_statement()? {
                        nodes.push(node);
                    }
                }
            }
        }
    }

    fn skip_whitespace(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r' | 0x0c)) {
            self.pos += 1;
        }
    }

    fn parse_comment(&mut self) -> Result<Comment, Error> {
        let start = self.pos;
        let (line, column) = line_column(self.input, start);
        self.pos += 2;
        let text_start = self.pos;
        while self.pos < self.bytes.len() {
            if self.bytes[self.pos] == b'*' && self.bytes.get(self.pos + 1) == Some(&b'/') {
                let text = self.input[text_start..self.pos].to_string();
                self.pos += 2;
                return Ok(Comment { text, line, column });
            }
            self.pos += 1;
        }
        Err(self.error(start, "unterminated comment"))
    }

    /// Read one rule, at-rule or declaration. Returns `None` for an empty
    /// statement.
    fn parse_statement(&mut self) -> Result<Option<Node>, Error> {
        let start = self.pos;
        let (line, column) = line_column(self.input, start);
        let (prelude, terminator) = self.read_prelude()?;
        let prelude = strip_comments(&prelude);
        let trimmed = prelude.trim();

        match terminator {
            Terminator::Block => {
                // A custom property may hold a block value: --x: { … };
                if let Some((prop, _)) = split_declaration(trimmed) {
                    if prop.starts_with("--") {
                        let value = self.read_balanced_block(start)?;
                        let (value, important) = split_important(&format!("{{{value}}}"));
                        return Ok(Some(Node::Declaration(Declaration {
                            prop: prop.to_string(),
                            value,
                            important,
                            line,
                            column,
                        })));
                    }
                }
                if trimmed.is_empty() {
                    return Err(self.error(start, "expected a selector before {"));
                }
                let children = self.parse_nodes(true)?;
                if let Some(rest) = trimmed.strip_prefix('@') {
                    let (name, params) = split_at_rule(rest);
                    Ok(Some(Node::AtRule(AtRule {
                        name,
                        params,
                        children: Some(children),
                        line,
                        column,
                    })))
                } else {
                    Ok(Some(Node::Rule(Rule {
                        selector: normalize_space(trimmed),
                        children,
                        line,
                        column,
                    })))
                }
            }
            Terminator::Semicolon | Terminator::CloseBrace | Terminator::Eof => {
                if trimmed.is_empty() {
                    return Ok(None);
                }
                if let Some(rest) = trimmed.strip_prefix('@') {
                    let (name, params) = split_at_rule(rest);
                    if name.is_empty() {
                        return Err(self.error(start, "expected an at-rule name after @"));
                    }
                    return Ok(Some(Node::AtRule(AtRule {
                        name,
                        params,
                        children: None,
                        line,
                        column,
                    })));
                }
                match split_declaration(trimmed) {
                    Some((prop, raw_value)) => {
                        let (value, important) = split_important(raw_value.trim());
                        Ok(Some(Node::Declaration(Declaration {
                            prop: prop.to_string(),
                            value: normalize_space(&value),
                            important,
                            line,
                            column,
                        })))
                    }
                    None => Err(self.error(
                        start,
                        format!("expected a declaration or rule, got `{trimmed}`"),
                    )),
                }
            }
        }
    }

    /// Read until a top-level `{`, `;` or `}` (the `}` is not consumed).
    fn read_prelude(&mut self) -> Result<(String, Terminator), Error> {
        let start = self.pos;
        let mut depth = 0i32;
        while let Some(byte) = self.peek() {
            match byte {
                b'"' | b'\'' => self.skip_string()?,
                b'/' if self.bytes.get(self.pos + 1) == Some(&b'*') => {
                    self.parse_comment()?;
                }
                b'(' | b'[' => {
                    depth += 1;
                    self.pos += 1;
                }
                b')' | b']' => {
                    depth -= 1;
                    if depth < 0 {
                        return Err(self.error(self.pos, "unbalanced closing bracket"));
                    }
                    self.pos += 1;
                }
                b'{' if depth == 0 => {
                    let text = self.input[start..self.pos].to_string();
                    self.pos += 1;
                    return Ok((text, Terminator::Block));
                }
                b';' if depth == 0 => {
                    let text = self.input[start..self.pos].to_string();
                    self.pos += 1;
                    return Ok((text, Terminator::Semicolon));
                }
                b'}' if depth == 0 => {
                    let text = self.input[start..self.pos].to_string();
                    return Ok((text, Terminator::CloseBrace));
                }
                b'\\' => {
                    self.pos += 1;
                    if self.pos < self.bytes.len() {
                        self.pos += utf8_len(self.bytes[self.pos]);
                    }
                }
                _ => self.pos += utf8_len(byte),
            }
        }
        if depth != 0 {
            return Err(self.error(start, "unbalanced brackets"));
        }
        Ok((self.input[start..self.pos].to_string(), Terminator::Eof))
    }

    /// After a `{`, read raw text up to the matching `}` (consumed).
    fn read_balanced_block(&mut self, start: usize) -> Result<String, Error> {
        let text_start = self.pos;
        let mut depth = 1i32;
        while let Some(byte) = self.peek() {
            match byte {
                b'"' | b'\'' => self.skip_string()?,
                b'/' if self.bytes.get(self.pos + 1) == Some(&b'*') => {
                    self.parse_comment()?;
                }
                b'{' => {
                    depth += 1;
                    self.pos += 1;
                }
                b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        let text = self.input[text_start..self.pos].to_string();
                        self.pos += 1;
                        // Optional trailing semicolon.
                        self.skip_whitespace();
                        if self.peek() == Some(b';') {
                            self.pos += 1;
                        }
                        return Ok(text.trim().to_string());
                    }
                    self.pos += 1;
                }
                _ => self.pos += utf8_len(byte),
            }
        }
        Err(self.error(start, "unterminated block"))
    }

    fn skip_string(&mut self) -> Result<(), Error> {
        let start = self.pos;
        let quote = self.bytes[self.pos];
        self.pos += 1;
        while let Some(byte) = self.peek() {
            match byte {
                b'\\' => {
                    self.pos += 1;
                    if self.pos < self.bytes.len() {
                        self.pos += utf8_len(self.bytes[self.pos]);
                    }
                }
                b'\n' => return Err(self.error(start, "unterminated string")),
                b if b == quote => {
                    self.pos += 1;
                    return Ok(());
                }
                _ => self.pos += utf8_len(byte),
            }
        }
        Err(self.error(start, "unterminated string"))
    }
}

enum Terminator {
    Block,
    Semicolon,
    CloseBrace,
    Eof,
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

pub(crate) fn line_column(input: &str, pos: usize) -> (usize, usize) {
    let mut line = 1;
    let mut column = 1;
    for ch in input[..pos.min(input.len())].chars() {
        if ch == '\n' {
            line += 1;
            column = 1;
        } else {
            column += 1;
        }
    }
    (line, column)
}

/// Remove `/* … */` comments outside strings, replacing each with a space.
pub(crate) fn strip_comments(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    let mut quote: Option<u8> = None;
    while i < bytes.len() {
        let byte = bytes[i];
        match quote {
            Some(q) => {
                let len = utf8_len(byte);
                out.push_str(&input[i..i + len]);
                i += len;
                if byte == b'\\' && i < bytes.len() {
                    let len = utf8_len(bytes[i]);
                    out.push_str(&input[i..i + len]);
                    i += len;
                } else if byte == q {
                    quote = None;
                }
            }
            None => {
                if byte == b'/' && bytes.get(i + 1) == Some(&b'*') {
                    i += 2;
                    while i < bytes.len() && !(bytes[i] == b'*' && bytes.get(i + 1) == Some(&b'/'))
                    {
                        i += 1;
                    }
                    i = (i + 2).min(bytes.len());
                    out.push(' ');
                } else {
                    if byte == b'"' || byte == b'\'' {
                        quote = Some(byte);
                    }
                    let len = utf8_len(byte);
                    out.push_str(&input[i..i + len]);
                    i += len;
                }
            }
        }
    }
    out
}

/// Collapse whitespace runs outside strings to single spaces and trim.
pub(crate) fn normalize_space(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let mut pending_space = false;
    for ch in input.chars() {
        match quote {
            Some(q) => {
                out.push(ch);
                if escaped {
                    escaped = false;
                } else if ch == '\\' {
                    escaped = true;
                } else if ch == q {
                    quote = None;
                }
            }
            None => {
                if ch.is_whitespace() {
                    pending_space = !out.is_empty();
                } else {
                    if pending_space {
                        out.push(' ');
                        pending_space = false;
                    }
                    if ch == '"' || ch == '\'' {
                        quote = Some(ch);
                    }
                    out.push(ch);
                }
            }
        }
    }
    out
}

/// Split `prop: value` on the first top-level colon. The property must look
/// like one (no spaces, not starting with a digit or combinator), so a
/// selector such as `a:hover` is not mistaken for a declaration.
fn split_declaration(input: &str) -> Option<(&str, &str)> {
    let mut depth = 0i32;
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
                '(' | '[' => depth += 1,
                ')' | ']' => depth -= 1,
                ':' if depth == 0 => {
                    let prop = input[..i].trim();
                    if is_property_name(prop) {
                        return Some((prop, &input[i + 1..]));
                    }
                    return None;
                }
                '{' | ';' if depth == 0 => return None,
                _ => {}
            },
        }
    }
    None
}

fn is_property_name(prop: &str) -> bool {
    if prop.is_empty() || prop.chars().any(char::is_whitespace) {
        return false;
    }
    if let Some(rest) = prop.strip_prefix("--") {
        return !rest.is_empty()
            && rest
                .chars()
                .all(|c| c.is_alphanumeric() || c == '-' || c == '_');
    }
    let mut chars = prop.chars();
    match chars.next() {
        Some(c) if c.is_alphabetic() || c == '-' || c == '_' || c == '*' => {}
        _ => return false,
    }
    prop.chars()
        .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
}

fn split_at_rule(rest: &str) -> (String, String) {
    let rest = rest.trim_start();
    let end = rest
        .find(|c: char| c.is_whitespace() || c == '(')
        .unwrap_or(rest.len());
    (rest[..end].to_string(), normalize_space(rest[end..].trim()))
}

fn split_important(value: &str) -> (String, bool) {
    let lower = value.to_ascii_lowercase();
    if let Some(idx) = lower.rfind("!important") {
        if value[idx + "!important".len()..].trim().is_empty() {
            return (value[..idx].trim_end().to_string(), true);
        }
    }
    // Also accept `! important`.
    if let Some(idx) = lower.rfind('!') {
        if lower[idx + 1..].trim() == "important" {
            return (value[..idx].trim_end().to_string(), true);
        }
    }
    (value.to_string(), false)
}
