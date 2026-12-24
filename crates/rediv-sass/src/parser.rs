//! SCSS statement parsing. Expressions live in [`crate::expr`].

use crate::ast::{Expr, Param, Stmt, Template};
use crate::error::Error;
use crate::expr::{parse_expr, parse_template};

/// Parse SCSS source into statements.
pub fn parse(input: &str) -> Result<Vec<Stmt>, Error> {
    let mut parser = Parser {
        input,
        bytes: input.as_bytes(),
        pos: 0,
        depth: 0,
    };
    parser.parse_statements(false)
}

struct Parser<'a> {
    input: &'a str,
    bytes: &'a [u8],
    pos: usize,
    depth: usize,
}

/// Deepest allowed nesting of `{ }` blocks.
const MAX_BLOCK_DEPTH: usize = 64;

impl Parser<'_> {
    fn error(&self, pos: usize, message: impl Into<String>) -> Error {
        let (line, column) = line_column(self.input, pos);
        Error::new(message, line, column)
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn parse_statements(&mut self, in_block: bool) -> Result<Vec<Stmt>, Error> {
        if self.depth > MAX_BLOCK_DEPTH {
            return Err(self.error(self.pos, "blocks nested too deeply"));
        }
        self.depth += 1;
        let result = self.parse_statements_nested(in_block);
        self.depth -= 1;
        result
    }

    fn parse_statements_nested(&mut self, in_block: bool) -> Result<Vec<Stmt>, Error> {
        let mut stmts = Vec::new();
        loop {
            self.skip_trivia();
            match self.peek() {
                None => {
                    if in_block {
                        return Err(self.error(self.pos, "unexpected end of input, expected }"));
                    }
                    return Ok(stmts);
                }
                Some(b'}') => {
                    if !in_block {
                        return Err(self.error(self.pos, "unexpected }"));
                    }
                    self.pos += 1;
                    return Ok(stmts);
                }
                Some(b';') => self.pos += 1,
                Some(b'/') if self.bytes.get(self.pos + 1) == Some(&b'*') => {
                    stmts.push(Stmt::Comment(self.parse_block_comment()?));
                }
                Some(_) => stmts.extend(self.parse_statement()?),
            }
        }
    }

    /// Whitespace and `//` line comments.
    fn skip_trivia(&mut self) {
        loop {
            while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r' | 0x0c)) {
                self.pos += 1;
            }
            if self.input[self.pos..].starts_with("//") {
                while let Some(byte) = self.peek() {
                    if byte == b'\n' {
                        break;
                    }
                    self.pos += 1;
                }
            } else {
                break;
            }
        }
    }

    fn parse_block_comment(&mut self) -> Result<String, Error> {
        let start = self.pos;
        match self.input[start + 2..].find("*/") {
            Some(end) => {
                let text = self.input[start + 2..start + 2 + end].to_string();
                self.pos = start + 2 + end + 2;
                Ok(text)
            }
            None => Err(self.error(start, "unterminated comment")),
        }
    }

    fn parse_statement(&mut self) -> Result<Vec<Stmt>, Error> {
        let start = self.pos;
        let (line, column) = line_column(self.input, start);
        let (prelude, terminator) = self.read_prelude()?;
        let prelude = strip_comments(&prelude);
        let trimmed = prelude.trim();

        if let Some(rest) = trimmed.strip_prefix('@') {
            return self.parse_at_rule(rest, terminator, start, line, column);
        }

        match terminator {
            Terminator::Block => {
                // Nested properties: font: { family: …; } or
                // font: 12px { family: …; }
                if let Some((prop, value)) = split_declaration(trimmed) {
                    // `a:hover {` is a selector, `font: {` / `font: 12px {`
                    // is a nested property: the colon is followed by space
                    // or nothing, and a non-empty value needs a known root.
                    const NESTED_ROOTS: [&str; 12] = [
                        "font",
                        "background",
                        "border",
                        "margin",
                        "padding",
                        "flex",
                        "grid",
                        "text",
                        "list-style",
                        "transition",
                        "animation",
                        "outline",
                    ];
                    let nested_shape = value.trim().is_empty()
                        || (value.starts_with(char::is_whitespace) && NESTED_ROOTS.contains(&prop));
                    if is_property_name(prop) && nested_shape {
                        let body = self.parse_statements(true)?;
                        let all_declarations = body
                            .iter()
                            .all(|s| matches!(s, Stmt::Declaration { .. } | Stmt::Comment(_)));
                        if value.trim().is_empty() || all_declarations {
                            return expand_nested_properties(prop, value, body, line, column);
                        }
                        // It was a selector after all (a:hover { … }).
                        return Ok(vec![Stmt::Rule {
                            selector: parse_template(trimmed)?,
                            body,
                            line,
                            column,
                        }]);
                    }
                }
                if trimmed.is_empty() {
                    return Err(self.error(start, "expected a selector before {"));
                }
                let body = self.parse_statements(true)?;
                Ok(vec![Stmt::Rule {
                    selector: parse_template(trimmed)?,
                    body,
                    line,
                    column,
                }])
            }
            Terminator::Semicolon | Terminator::CloseBrace | Terminator::Eof => {
                if trimmed.is_empty() {
                    return Ok(Vec::new());
                }
                if let Some(rest) = trimmed.strip_prefix('$') {
                    return Ok(vec![self.parse_var_decl(rest, start, line, column)?]);
                }
                match split_declaration(trimmed) {
                    Some((prop, raw_value)) => {
                        let (value, important) = split_important(raw_value.trim());
                        Ok(vec![Stmt::Declaration {
                            prop: parse_template(prop)?,
                            value: parse_expr(&value).map_err(|e| e.at(line, column))?,
                            important,
                            line,
                            column,
                        }])
                    }
                    None => Err(self.error(
                        start,
                        format!("expected a declaration or rule, got `{trimmed}`"),
                    )),
                }
            }
        }
    }

    fn parse_var_decl(
        &self,
        rest: &str,
        start: usize,
        line: usize,
        column: usize,
    ) -> Result<Stmt, Error> {
        let Some((name, raw_value)) = rest.split_once(':') else {
            return Err(self.error(start, "expected : in variable declaration"));
        };
        let name = name.trim().to_string();
        let mut value_text = raw_value.trim().to_string();
        let mut default = false;
        let mut global = false;
        loop {
            if let Some(stripped) = strip_suffix_flag(&value_text, "!default") {
                default = true;
                value_text = stripped;
            } else if let Some(stripped) = strip_suffix_flag(&value_text, "!global") {
                global = true;
                value_text = stripped;
            } else {
                break;
            }
        }
        Ok(Stmt::VarDecl {
            name,
            value: parse_expr(&value_text).map_err(|e| e.at(line, column))?,
            default,
            global,
            line,
            column,
        })
    }

    fn parse_at_rule(
        &mut self,
        rest: &str,
        terminator: Terminator,
        start: usize,
        line: usize,
        column: usize,
    ) -> Result<Vec<Stmt>, Error> {
        let rest = rest.trim_start();
        let name_end = rest
            .find(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_'))
            .unwrap_or(rest.len());
        let name = &rest[..name_end];
        let params = rest[name_end..].trim();
        let has_block = matches!(terminator, Terminator::Block);

        match name {
            "mixin" | "function" => {
                if !has_block {
                    return Err(self.error(start, format!("@{name} needs a body")));
                }
                let (def_name, def_params) = parse_signature(params)?;
                let body = self.parse_statements(true)?;
                Ok(vec![if name == "mixin" {
                    Stmt::MixinDef {
                        name: def_name,
                        params: def_params,
                        body,
                    }
                } else {
                    Stmt::FunctionDef {
                        name: def_name,
                        params: def_params,
                        body,
                    }
                }])
            }
            "include" => {
                let (namespace, inc_name, args, kwargs) = parse_call(params)?;
                let content = if has_block {
                    Some(self.parse_statements(true)?)
                } else {
                    None
                };
                Ok(vec![Stmt::Include {
                    namespace,
                    name: inc_name,
                    args,
                    kwargs,
                    content,
                    line,
                    column,
                }])
            }
            "content" => {
                if has_block {
                    self.parse_statements(true)?;
                }
                Ok(vec![Stmt::Content])
            }
            "return" => Ok(vec![Stmt::Return(
                parse_expr(params).map_err(|e| e.at(line, column))?,
            )]),
            "debug" => Ok(vec![Stmt::Debug(parse_expr(params)?)]),
            "warn" => Ok(vec![Stmt::Warn(parse_expr(params)?)]),
            "error" => Ok(vec![Stmt::Error(parse_expr(params)?)]),
            "if" => {
                if !has_block {
                    return Err(self.error(start, "@if needs a body"));
                }
                let mut branches = vec![(
                    Some(parse_expr(params).map_err(|e| e.at(line, column))?),
                    self.parse_statements(true)?,
                )];
                loop {
                    let saved = self.pos;
                    self.skip_trivia();
                    if !self.input[self.pos..].starts_with("@else") {
                        self.pos = saved;
                        break;
                    }
                    self.pos += "@else".len();
                    let (prelude, term) = self.read_prelude()?;
                    if !matches!(term, Terminator::Block) {
                        return Err(self.error(start, "@else needs a body"));
                    }
                    let prelude = strip_comments(&prelude);
                    let condition = prelude.trim();
                    let condition = if condition.is_empty() {
                        None
                    } else if let Some(cond) = condition.strip_prefix("if") {
                        Some(parse_expr(cond.trim())?)
                    } else {
                        return Err(
                            self.error(start, format!("expected @else if, got @else {condition}"))
                        );
                    };
                    let is_final = condition.is_none();
                    branches.push((condition, self.parse_statements(true)?));
                    if is_final {
                        break;
                    }
                }
                Ok(vec![Stmt::If { branches }])
            }
            "else" => Err(self.error(start, "@else without @if")),
            "for" => {
                if !has_block {
                    return Err(self.error(start, "@for needs a body"));
                }
                let (var, from, to, inclusive) = parse_for_header(params)
                    .ok_or_else(|| self.error(start, "expected @for $var from A through B"))?;
                Ok(vec![Stmt::For {
                    var,
                    from,
                    to,
                    inclusive,
                    body: self.parse_statements(true)?,
                }])
            }
            "each" => {
                if !has_block {
                    return Err(self.error(start, "@each needs a body"));
                }
                let (vars, list) = parse_each_header(params)
                    .ok_or_else(|| self.error(start, "expected @each $var in list"))?;
                Ok(vec![Stmt::Each {
                    vars,
                    list,
                    body: self.parse_statements(true)?,
                }])
            }
            "while" => {
                if !has_block {
                    return Err(self.error(start, "@while needs a body"));
                }
                Ok(vec![Stmt::While {
                    condition: parse_expr(params)?,
                    body: self.parse_statements(true)?,
                }])
            }
            "import" => {
                if has_block {
                    self.parse_statements(true)?;
                }
                Ok(vec![Stmt::Import {
                    params: params.to_string(),
                    line,
                    column,
                }])
            }
            "use" => Ok(vec![parse_use(params, line, column)?]),
            "forward" => {
                // Treated like @use … as * for this subset.
                let mut stmt = parse_use(params, line, column)?;
                if let Stmt::Use {
                    star, namespace, ..
                } = &mut stmt
                {
                    *star = true;
                    *namespace = None;
                }
                Ok(vec![stmt])
            }
            "extend" => {
                let (selector, optional) = match strip_suffix_flag(params, "!optional") {
                    Some(stripped) => (stripped, true),
                    None => (params.to_string(), false),
                };
                Ok(vec![Stmt::Extend {
                    selector: parse_template(selector.trim())?,
                    optional,
                    line,
                    column,
                }])
            }
            _ => {
                let body = if has_block {
                    Some(self.parse_statements(true)?)
                } else {
                    None
                };
                Ok(vec![Stmt::AtRule {
                    name: name.to_string(),
                    params: parse_template(params)?,
                    body,
                    line,
                    column,
                }])
            }
        }
    }

    /// Read until a top-level `{`, `;` or `}` (the `}` is not consumed).
    /// Interpolation `#{…}` does not count as a block.
    fn read_prelude(&mut self) -> Result<(String, Terminator), Error> {
        let start = self.pos;
        let mut depth = 0i32;
        let mut interp = 0i32;
        while let Some(byte) = self.peek() {
            match byte {
                b'"' | b'\'' => self.skip_string()?,
                b'/' if self.bytes.get(self.pos + 1) == Some(&b'/') && depth == 0 => {
                    // Line comment, unless it is part of a url(…).
                    while let Some(b) = self.peek() {
                        if b == b'\n' {
                            break;
                        }
                        self.pos += 1;
                    }
                }
                b'/' if self.bytes.get(self.pos + 1) == Some(&b'*') => {
                    self.parse_block_comment()?;
                }
                b'#' if self.bytes.get(self.pos + 1) == Some(&b'{') => {
                    interp += 1;
                    self.pos += 2;
                }
                b'(' | b'[' => {
                    depth += 1;
                    self.pos += 1;
                }
                b')' | b']' => {
                    depth -= 1;
                    self.pos += 1;
                }
                b'{' if depth == 0 && interp == 0 => {
                    let text = self.input[start..self.pos].to_string();
                    self.pos += 1;
                    return Ok((text, Terminator::Block));
                }
                b';' if depth == 0 && interp == 0 => {
                    let text = self.input[start..self.pos].to_string();
                    self.pos += 1;
                    return Ok((text, Terminator::Semicolon));
                }
                b'}' => {
                    if interp > 0 {
                        interp -= 1;
                        self.pos += 1;
                    } else if depth == 0 {
                        let text = self.input[start..self.pos].to_string();
                        return Ok((text, Terminator::CloseBrace));
                    } else {
                        self.pos += 1;
                    }
                }
                b'\\' => {
                    self.pos += 1;
                    if self.pos < self.bytes.len() {
                        self.pos += crate::expr::utf8_len(self.bytes[self.pos]);
                    }
                }
                _ => self.pos += crate::expr::utf8_len(byte),
            }
        }
        Ok((self.input[start..self.pos].to_string(), Terminator::Eof))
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
                        self.pos += crate::expr::utf8_len(self.bytes[self.pos]);
                    }
                }
                b if b == quote => {
                    self.pos += 1;
                    return Ok(());
                }
                _ => self.pos += crate::expr::utf8_len(byte),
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

fn expand_nested_properties(
    prop: &str,
    value: &str,
    body: Vec<Stmt>,
    line: usize,
    column: usize,
) -> Result<Vec<Stmt>, Error> {
    let mut out = Vec::new();
    if !value.trim().is_empty() {
        out.push(Stmt::Declaration {
            prop: Template::plain(prop),
            value: parse_expr(value.trim())?,
            important: false,
            line,
            column,
        });
    }
    for stmt in body {
        match stmt {
            Stmt::Declaration {
                prop: sub,
                value,
                important,
                line,
                column,
            } => {
                let mut parts = vec![crate::ast::TemplatePart::Text(format!("{prop}-"))];
                parts.extend(sub.0);
                out.push(Stmt::Declaration {
                    prop: Template(parts),
                    value,
                    important,
                    line,
                    column,
                });
            }
            other => out.push(other),
        }
    }
    Ok(out)
}

/// `name($a, $b: default, $rest...)` or just `name`.
fn parse_signature(params: &str) -> Result<(String, Vec<Param>), Error> {
    let params = params.trim();
    let Some(open) = params.find('(') else {
        return Ok((params.to_string(), Vec::new()));
    };
    let name = params[..open].trim().to_string();
    let inner = params[open + 1..]
        .strip_suffix(')')
        .ok_or_else(|| Error::message("expected ) in parameter list"))?;
    let mut result = Vec::new();
    for part in split_top_level(inner, ',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let (part, rest) = match part.strip_suffix("...") {
            Some(stripped) => (stripped.trim(), true),
            None => (part, false),
        };
        let (name, default) = match part.split_once(':') {
            Some((name, default)) => (
                name.trim().trim_start_matches('$').to_string(),
                Some(parse_expr(default.trim())?),
            ),
            None => (part.trim_start_matches('$').to_string(), None),
        };
        result.push(Param {
            name,
            default,
            rest,
        });
    }
    Ok((name, result))
}

type ParsedCall = (Option<String>, String, Vec<Expr>, Vec<(String, Expr)>);

/// `[ns.]name(args…)` for `@include`.
fn parse_call(params: &str) -> Result<ParsedCall, Error> {
    let params = params.trim();
    let (head, args_text) = match params.find('(') {
        Some(open) => (
            params[..open].trim(),
            Some(
                params[open + 1..]
                    .strip_suffix(')')
                    .ok_or_else(|| Error::message("expected ) in @include"))?,
            ),
        ),
        None => (params, None),
    };
    let (namespace, name) = match head.split_once('.') {
        Some((ns, name)) => (Some(ns.trim().to_string()), name.trim().to_string()),
        None => (None, head.to_string()),
    };
    let mut args = Vec::new();
    let mut kwargs = Vec::new();
    if let Some(text) = args_text {
        for part in split_top_level(text, ',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            if let Some(rest) = part.strip_prefix('$') {
                if let Some((kw, value)) = rest.split_once(':') {
                    if !value.trim_start().starts_with(':') {
                        kwargs.push((kw.trim().to_string(), parse_expr(value.trim())?));
                        continue;
                    }
                }
            }
            let (part, splat) = match part.strip_suffix("...") {
                Some(stripped) => (stripped.trim(), true),
                None => (part, false),
            };
            let expr = parse_expr(part)?;
            args.push(if splat {
                Expr::Unary("...".into(), Box::new(expr))
            } else {
                expr
            });
        }
    }
    Ok((namespace, name, args, kwargs))
}

fn parse_for_header(params: &str) -> Option<(String, Expr, Expr, bool)> {
    let (var, rest) = params.trim().split_once(" from ")?;
    let var = var.trim().trim_start_matches('$').to_string();
    let (from, to, inclusive) = if let Some((from, to)) = rest.split_once(" through ") {
        (from, to, true)
    } else if let Some((from, to)) = rest.split_once(" to ") {
        (from, to, false)
    } else {
        return None;
    };
    Some((
        var,
        parse_expr(from.trim()).ok()?,
        parse_expr(to.trim()).ok()?,
        inclusive,
    ))
}

fn parse_each_header(params: &str) -> Option<(Vec<String>, Expr)> {
    let (vars, list) = params.trim().split_once(" in ")?;
    let vars = vars
        .split(',')
        .map(|v| v.trim().trim_start_matches('$').to_string())
        .collect();
    Some((vars, parse_expr(list.trim()).ok()?))
}

fn parse_use(params: &str, line: usize, column: usize) -> Result<Stmt, Error> {
    let params = params.trim();
    let quote = params
        .chars()
        .next()
        .filter(|c| *c == '"' || *c == '\'')
        .ok_or_else(|| Error::new("@use needs a quoted path", line, column))?;
    let rest = &params[quote.len_utf8()..];
    let close = rest
        .find(quote)
        .ok_or_else(|| Error::new("unterminated @use path", line, column))?;
    let path = rest[..close].to_string();
    let mut tail = rest[close + quote.len_utf8()..].trim().to_string();
    let mut namespace = None;
    let mut star = false;
    let mut config = Vec::new();
    if let Some(after) = tail.strip_prefix("as ") {
        let after = after.trim_start();
        let end = after.find(char::is_whitespace).unwrap_or(after.len());
        let ns = &after[..end];
        if ns == "*" {
            star = true;
        } else {
            namespace = Some(ns.to_string());
        }
        tail = after[end..].trim().to_string();
    }
    if let Some(after) = tail.strip_prefix("with") {
        let after = after.trim();
        let inner = after
            .strip_prefix('(')
            .and_then(|s| s.strip_suffix(')'))
            .ok_or_else(|| Error::new("expected @use … with ($var: value)", line, column))?;
        for part in split_top_level(inner, ',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            let (name, value) = part
                .split_once(':')
                .ok_or_else(|| Error::new("expected $var: value in @use with", line, column))?;
            config.push((
                name.trim().trim_start_matches('$').to_string(),
                parse_expr(value.trim())?,
            ));
        }
    }
    Ok(Stmt::Use {
        path,
        namespace,
        star,
        config,
        line,
        column,
    })
}

pub(crate) fn split_top_level(input: &str, separator: char) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut start = 0;
    for (i, ch) in input.char_indices() {
        match quote {
            Some(q) => {
                if ch == q {
                    quote = None;
                }
            }
            None => match ch {
                '"' | '\'' => quote = Some(ch),
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => depth -= 1,
                c if c == separator && depth == 0 => {
                    parts.push(&input[start..i]);
                    start = i + c.len_utf8();
                }
                _ => {}
            },
        }
    }
    parts.push(&input[start..]);
    parts
}

fn split_declaration(input: &str) -> Option<(&str, &str)> {
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let ch = bytes[i] as char;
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
                '#' if bytes.get(i + 1) == Some(&b'{') => {
                    // Skip interpolation.
                    let mut d = 1;
                    i += 2;
                    while i < bytes.len() && d > 0 {
                        match bytes[i] {
                            b'{' => d += 1,
                            b'}' => d -= 1,
                            _ => {}
                        }
                        if d > 0 {
                            i += 1;
                        }
                    }
                }
                ':' if depth == 0 => {
                    let prop = input[..i].trim();
                    // `a:hover` in a selector: colon glued to a word and
                    // followed by a word is a pseudo-class, unless the
                    // property is a known nested-property root handled by
                    // the caller through the block contents.
                    return Some((prop, &input[i + 1..]));
                }
                _ => {}
            },
        }
        i += 1;
    }
    None
}

fn is_property_name(prop: &str) -> bool {
    !prop.is_empty()
        && !prop.chars().any(char::is_whitespace)
        && prop
            .chars()
            .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
        && !prop.chars().next().unwrap().is_ascii_digit()
}

fn strip_suffix_flag(value: &str, flag: &str) -> Option<String> {
    let trimmed = value.trim_end();
    trimmed
        .strip_suffix(flag)
        .map(|stripped| stripped.trim_end().to_string())
}

fn split_important(value: &str) -> (String, bool) {
    match strip_suffix_flag(value, "!important") {
        Some(stripped) => (stripped, true),
        None => (value.to_string(), false),
    }
}

pub(crate) fn strip_comments(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;
    let mut quote: Option<u8> = None;
    let mut depth = 0i32;
    while i < bytes.len() {
        match quote {
            Some(q) => {
                let len = crate::expr::utf8_len(bytes[i]);
                out.push_str(&input[i..i + len]);
                if bytes[i] == q {
                    quote = None;
                }
                i += len;
            }
            None => {
                if input[i..].starts_with("/*") {
                    match input[i + 2..].find("*/") {
                        Some(end) => i += 2 + end + 2,
                        None => break,
                    }
                    out.push(' ');
                } else if input[i..].starts_with("//") && depth == 0 {
                    while i < bytes.len() && bytes[i] != b'\n' {
                        i += 1;
                    }
                    out.push(' ');
                } else {
                    match bytes[i] {
                        b'"' | b'\'' => quote = Some(bytes[i]),
                        b'(' | b'[' => depth += 1,
                        b')' | b']' => depth -= 1,
                        _ => {}
                    }
                    let len = crate::expr::utf8_len(bytes[i]);
                    out.push_str(&input[i..i + len]);
                    i += len;
                }
            }
        }
    }
    out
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
