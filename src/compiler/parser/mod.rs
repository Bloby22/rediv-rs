//! Parser for markup expressions embedded in Rust source.
//!
//! Rust is not parsed: it is copied through while brackets, strings and
//! comments are tracked. Where an expression can start and `<` opens a tag,
//! the markup is parsed into [`ast`](crate::compiler::ast) nodes and replaced
//! by the code [`codegen`](crate::compiler::codegen) makes for them. Rust
//! inside markup goes through the same scan, so markup can nest in it.

pub mod attribute;
pub mod control;
pub mod disambiguate;
pub mod element;
pub mod expr;
pub mod fragment;
pub mod rust_scan;
pub mod text;

use crate::compiler::analyze::html_rules::{is_component_path, is_void, raw_text_end};
use crate::compiler::ast::*;
use crate::compiler::codegen;
use crate::compiler::diagnostics::Diagnostic;
use crate::compiler::span::Span;
use rust_scan::{is_ident, skip_opaque};

/// Deepest allowed nesting of markup and Rust blocks.
const MAX_DEPTH: usize = 64;

type Parsed<T> = Result<T, Diagnostic>;

/// Turn the contents of an `.rsx` file into Rust source.
pub fn transpile(source: &str) -> Result<String, Diagnostic> {
    let mut parser = Parser {
        source,
        pos: 0,
        depth: 0,
        component: None,
    };
    let code = parser.rust(&[])?;
    if parser.pos < source.len() {
        return Err(parser.error("unmatched closing bracket"));
    }
    Ok(code)
}

struct Parser<'a> {
    source: &'a str,
    pos: usize,
    depth: usize,
    /// The `#[component]` being parsed.
    component: Option<Scope>,
}

/// What `<style scoped>` needs to know about the surrounding component.
#[derive(Default)]
struct Scope {
    /// The CSS of each scoped style found so far.
    css: Vec<String>,
    /// Set on the second pass, once there is known to be a scoped style.
    marker: Option<String>,
}

impl<'a> Parser<'a> {
    fn rest(&self) -> &'a str {
        &self.source[self.pos..]
    }

    fn span_at(&self, at: usize) -> Span {
        let before = &self.source[..at];
        let line = before.matches('\n').count() + 1;
        let col = before[before.rfind('\n').map_or(0, |i| i + 1)..]
            .chars()
            .count()
            + 1;
        Span::new(at, at, line as u32, col as u32)
    }

    fn error(&self, message: impl Into<String>) -> Diagnostic {
        Diagnostic::error(message, self.span_at(self.pos))
    }

    fn eat(&mut self, token: &str) -> bool {
        let found = self.rest().starts_with(token);
        if found {
            self.pos += token.len();
        }
        found
    }

    fn expect(&mut self, token: &str) -> Parsed<()> {
        if self.eat(token) {
            Ok(())
        } else {
            Err(self.error(format!("expected `{token}`")))
        }
    }

    /// Skip whitespace and comments.
    fn trivia(&mut self) {
        loop {
            let trimmed = self.rest().trim_start();
            self.pos = self.source.len() - trimmed.len();
            if !(trimmed.starts_with("//") || trimmed.starts_with("/*")) {
                return;
            }
            self.pos = skip_opaque(self.source, self.pos).unwrap_or(self.source.len());
        }
    }

    fn name(&mut self) -> &'a str {
        let start = self.pos;
        let bytes = self.source.as_bytes();
        while self.pos < bytes.len()
            && (is_ident(bytes[self.pos]) || matches!(bytes[self.pos], b'-' | b':'))
        {
            self.pos += 1;
        }
        &self.source[start..self.pos]
    }

    fn keyword(&mut self, word: &str) -> bool {
        let found = self.rest().starts_with(word)
            && !self
                .rest()
                .as_bytes()
                .get(word.len())
                .is_some_and(|&b| is_ident(b));
        if found {
            self.pos += word.len();
        }
        found
    }

    /// Copy Rust, transpiling any markup in it, up to the first of `stops`
    /// or an unmatched closing bracket, neither of which is consumed.
    fn rust(&mut self, stops: &[&str]) -> Parsed<String> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(self.error("code nested too deeply"));
        }
        let mut out = String::new();
        let mut brackets = Vec::new();
        // Whether an expression may start here, which makes `<` markup.
        let mut expression = true;
        while self.pos < self.source.len() {
            if brackets.is_empty() && stops.iter().any(|stop| self.rest().starts_with(stop)) {
                break;
            }
            let byte = self.source.as_bytes()[self.pos];
            if let Some(end) = skip_opaque(self.source, self.pos) {
                let token = &self.source[self.pos..end];
                if !(token.starts_with("//") || token.starts_with("/*")) {
                    expression = false;
                }
                out.push_str(token);
                self.pos = end;
                continue;
            }
            if self.rest().starts_with("#[component]") {
                self.pos += "#[component]".len();
                out.push_str(&self.component()?);
                expression = true;
                continue;
            }
            if byte == b'<' && expression && self.starts_markup() {
                let node = self.node()?;
                out.push_str(&codegen::node(&node));
                expression = false;
                continue;
            }
            if is_ident(byte) {
                let word = self.name_without_separators();
                expression = matches!(word, "return" | "else" | "break" | "in");
                out.push_str(word);
                continue;
            }
            match byte {
                b'(' | b'[' | b'{' => brackets.push(byte),
                b')' | b']' | b'}' if brackets.pop().is_none() => break,
                _ => {}
            }
            let ch = self.rest().chars().next().unwrap_or_default();
            if !ch.is_whitespace() {
                // `->` and a closing generic `>` are followed by types.
                expression = matches!(ch, '(' | '[' | '{' | '}' | ',' | ';' | '=' | '&' | '|')
                    || (ch == '>' && out.ends_with('='));
            }
            out.push(ch);
            self.pos += ch.len_utf8();
        }
        if !brackets.is_empty() {
            return Err(self.error("unclosed bracket"));
        }
        self.depth -= 1;
        Ok(out)
    }

    fn name_without_separators(&mut self) -> &'a str {
        let start = self.pos;
        let bytes = self.source.as_bytes();
        while self.pos < bytes.len() && is_ident(bytes[self.pos]) {
            self.pos += 1;
        }
        &self.source[start..self.pos]
    }

    /// Whether the `<` here opens a tag, not a qualified path.
    fn starts_markup(&self) -> bool {
        let after = &self.rest()[1..];
        if after.starts_with('>') {
            return true;
        }
        if !after.starts_with(|c: char| c.is_ascii_alphabetic()) {
            return false;
        }
        let end = after
            .find(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '-' | ':')))
            .unwrap_or(after.len());
        let next = after[end..].trim_start();
        // `<T as Trait>::f`, `<Vec<u8>>::new`, `<T>::f`
        !(next.starts_with("as ") || next.starts_with('<') || next.starts_with(">::"))
    }

    /// An element, component call or fragment, starting at `<`.
    fn node(&mut self) -> Parsed<Node> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(self.error("markup nested too deeply"));
        }
        let span = self.span_at(self.pos);
        self.expect("<")?;
        if self.eat(">") {
            let children = self.children("</>")?;
            self.expect("</>")?;
            self.depth -= 1;
            return Ok(Node::Fragment(Fragment { children, span }));
        }
        let tag = self.name().to_string();
        let mut attrs = self.attrs()?;
        let component = is_component_path(&tag);
        let closed = self.eat("/>");
        if !closed {
            self.expect(">")?;
        }
        let void = !component && is_void(&tag);
        let node = if tag == "style" || tag == "script" {
            let code = if closed {
                String::new()
            } else {
                let end = raw_text_end(self.source, &tag, self.pos)
                    .ok_or_else(|| Diagnostic::error(format!("<{tag}> is never closed"), span))?;
                let code = self.source[self.pos..end].to_string();
                self.pos = end;
                self.close(&tag)?;
                code
            };
            if tag == "script" {
                Node::Script(ScriptNode { attrs, code, span })
            } else {
                self.style(&attrs, code, span)?
            }
        } else {
            let children = if closed || void {
                Vec::new()
            } else {
                let close = format!("</{tag}");
                let children = self.children(&close)?;
                if !self.rest().starts_with(&close) {
                    return Err(Diagnostic::error(format!("<{tag}> is never closed"), span));
                }
                self.close(&tag)?;
                children
            };
            if let Some(marker) = self.component.as_ref().and_then(|c| c.marker.as_ref())
                && !component
            {
                attrs.push(Attr::Named {
                    name: marker.clone(),
                    value: AttrValue::Str(String::new()),
                    span,
                });
            }
            if component {
                Node::Component(ComponentCall {
                    path: tag,
                    attrs,
                    children,
                    span,
                })
            } else {
                Node::Element(Element {
                    tag,
                    attrs,
                    children,
                    span,
                })
            }
        };
        self.depth -= 1;
        Ok(node)
    }

    fn style(&mut self, attrs: &[Attr], css: String, span: Span) -> Parsed<Node> {
        let scoped = match attrs {
            [] => false,
            [
                Attr::Named {
                    name,
                    value: AttrValue::None,
                    ..
                },
            ] if name == "scoped" => true,
            _ => {
                return Err(Diagnostic::error(
                    "`scoped` is the only attribute <style> takes",
                    span,
                ));
            }
        };
        if !scoped {
            return Ok(Node::Style(StyleNode { css, scoped, span }));
        }
        let Some(component) = self.component.as_mut() else {
            return Err(Diagnostic::error(
                "<style scoped> must be inside a #[component] function",
                span,
            ));
        };
        component.css.push(css.clone());
        let css = match &component.marker {
            Some(marker) => codegen::scoped::scope(&css, marker)
                .map_err(|message| Diagnostic::error(message, span))?,
            // Thrown away: the component is parsed again with a marker.
            None => css,
        };
        Ok(Node::Style(StyleNode { css, scoped, span }))
    }

    fn close(&mut self, tag: &str) -> Parsed<()> {
        self.expect("</")?;
        if !self.name().eq_ignore_ascii_case(tag) {
            return Err(self.error(format!("expected </{tag}>")));
        }
        self.trivia();
        self.expect(">")
    }

    fn attrs(&mut self) -> Parsed<Vec<Attr>> {
        let mut attrs = Vec::new();
        loop {
            self.trivia();
            let span = self.span_at(self.pos);
            if self.rest().starts_with('>') || self.rest().starts_with("/>") {
                return Ok(attrs);
            }
            if self.eat("{") {
                self.trivia();
                self.expect("..")?;
                let expr = self.rust(&[])?.trim().to_string();
                self.expect("}")?;
                attrs.push(Attr::Spread { expr, span });
                continue;
            }
            let name = self.name().to_string();
            if name.is_empty() {
                return Err(self.error("expected an attribute, `>` or `/>`"));
            }
            self.trivia();
            let value = if self.eat("=") {
                self.trivia();
                if self.eat("{") {
                    let code = self.rust(&[])?.trim().to_string();
                    if code.is_empty() {
                        return Err(self.error(format!("`{name}` has an empty value")));
                    }
                    self.expect("}")?;
                    AttrValue::Expr(code)
                } else {
                    let quote = self.rest().chars().next().unwrap_or_default();
                    if quote != '"' && quote != '\'' {
                        return Err(self.error("expected \"text\" or {expression}"));
                    }
                    self.pos += 1;
                    let end = self
                        .rest()
                        .find(quote)
                        .ok_or_else(|| self.error("unterminated attribute value"))?;
                    let value = decode_entities(&self.rest()[..end]);
                    self.pos += end + 1;
                    AttrValue::Str(value)
                }
            } else {
                AttrValue::None
            };
            attrs.push(Attr::Named { name, value, span });
        }
    }

    /// Markup content up to `close` (or `}` inside a control block).
    fn children(&mut self, close: &str) -> Parsed<Vec<Node>> {
        let mut children = Vec::new();
        // `</div` is searched for; `</div>` is what to tell the author.
        let wanted = match close {
            "}" | "</>" => close.to_string(),
            tag => format!("{tag}>"),
        };
        loop {
            let span = self.span_at(self.pos);
            let end = self
                .rest()
                .find(['<', '{', '}'])
                .unwrap_or(self.rest().len());
            if end > 0 {
                if let Some(text) = collapse_text(&self.rest()[..end]) {
                    children.push(Node::Text(TextNode {
                        literal: format!("{text:?}"),
                        span,
                    }));
                }
                self.pos += end;
                continue;
            }
            if self.pos >= self.source.len() {
                return Err(self.error(format!("expected `{wanted}`")));
            }
            if self.rest().starts_with(close) {
                return Ok(children);
            }
            if self.rest().starts_with("<!--") {
                let end = self
                    .rest()
                    .find("-->")
                    .ok_or_else(|| self.error("unterminated comment"))?;
                self.pos += end + 3;
            } else if self.rest().starts_with("</") {
                return Err(self.error(format!("mismatched closing tag, expected `{wanted}`")));
            } else if self.rest().starts_with('<') {
                children.push(self.node()?);
            } else if self.rest().starts_with('}') {
                return Err(self.error("unexpected `}` in markup; write {\"}\"} for a brace"));
            } else {
                children.extend(self.braces()?);
            }
        }
    }

    /// `{...}` in markup: a comment, control flow or a Rust expression.
    fn braces(&mut self) -> Parsed<Option<Node>> {
        let span = self.span_at(self.pos);
        self.expect("{")?;
        self.trivia();
        if self.eat("}") {
            return Ok(None);
        }
        let node = if self.keyword("if") {
            Node::If(self.if_node(span)?)
        } else if self.keyword("for") {
            Node::For(self.for_node(span)?)
        } else if self.keyword("match") {
            Node::Match(self.match_node(span)?)
        } else {
            let code = self.rust(&[])?.trim().to_string();
            Node::Expr(ExprNode { code, span })
        };
        self.trivia();
        self.expect("}")?;
        Ok(Some(node))
    }

    fn block(&mut self) -> Parsed<Vec<Node>> {
        self.expect("{")?;
        let children = self.children("}")?;
        self.expect("}")?;
        Ok(children)
    }

    /// Rust up to the `{` that opens a block of markup.
    fn head(&mut self, stops: &[&str], what: &str) -> Parsed<String> {
        let code = self.rust(stops)?.trim().to_string();
        if code.is_empty() {
            return Err(self.error(format!("expected {what}")));
        }
        Ok(code)
    }

    fn if_node(&mut self, span: Span) -> Parsed<IfNode> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(self.error("`else if` chain too long"));
        }
        let cond = self.head(&["{"], "a condition")?;
        let then = self.block()?;
        self.trivia();
        let otherwise = if self.keyword("else") {
            self.trivia();
            let span = self.span_at(self.pos);
            Some(if self.keyword("if") {
                Else::If(Box::new(self.if_node(span)?))
            } else {
                Else::Block(self.block()?)
            })
        } else {
            None
        };
        self.depth -= 1;
        Ok(IfNode {
            cond,
            then,
            otherwise,
            span,
        })
    }

    /// `for pat in iter key={k} { ... }`
    fn for_node(&mut self, span: Span) -> Parsed<ForNode> {
        self.trivia();
        let pat = self.head(&[" in ", "\nin ", " in\n"], "a pattern")?;
        self.trivia();
        if !self.keyword("in") {
            return Err(self.error("expected `in`"));
        }
        let iter = self.head(&["key={", "{"], "an iterator")?;
        let key = if self.eat("key={") {
            let key = self.head(&[], "a key")?;
            self.expect("}")?;
            self.trivia();
            Some(key)
        } else {
            None
        };
        let body = self.block()?;
        Ok(ForNode {
            pat,
            iter,
            key,
            body,
            span,
        })
    }

    fn match_node(&mut self, span: Span) -> Parsed<MatchNode> {
        let scrutinee = self.head(&["{"], "a value to match")?;
        self.expect("{")?;
        let mut arms = Vec::new();
        loop {
            self.trivia();
            if self.eat("}") {
                break;
            }
            let span = self.span_at(self.pos);
            let pat = self.head(&["=>", " if ", "\nif "], "a pattern")?;
            self.trivia();
            let guard = if self.keyword("if") {
                Some(self.head(&["=>"], "a guard")?)
            } else {
                None
            };
            self.expect("=>")?;
            self.trivia();
            let body = if self.rest().starts_with('<') {
                vec![self.node()?]
            } else if self.rest().starts_with('{') {
                self.block()?
            } else {
                return Err(self.error("a match arm must be `<markup>` or `{ markup }`"));
            };
            self.trivia();
            self.eat(",");
            arms.push(Arm {
                pat,
                guard,
                body,
                span,
            });
        }
        Ok(MatchNode {
            scrutinee,
            arms,
            span,
        })
    }

    /// The function following `#[component]`.
    fn component(&mut self) -> Parsed<String> {
        self.trivia();
        let span = self.span_at(self.pos);
        let mut attrs = Vec::new();
        while self.rest().starts_with('#') {
            let start = self.pos;
            self.pos += 1;
            self.expect("[")?;
            self.rust(&[])?;
            self.expect("]")?;
            attrs.push(self.source[start..self.pos].to_string());
            self.trivia();
        }
        let start = self.pos;
        while !self.keyword("fn") {
            if self.rest().is_empty() || self.rest().starts_with('{') {
                return Err(Diagnostic::error(
                    "#[component] must be on a function",
                    span,
                ));
            }
            self.pos += self.rest().chars().next().map_or(1, char::len_utf8);
        }
        let vis = self.source[start..self.pos - 2].trim().to_string();
        self.trivia();
        let name = self.name_without_separators().to_string();
        self.trivia();
        let generics = if self.rest().starts_with('<') {
            let start = self.pos;
            let mut depth = 0;
            while let Some(ch) = self.rest().chars().next() {
                self.pos += ch.len_utf8();
                match ch {
                    '<' => depth += 1,
                    '>' if !self.source[..self.pos - 1].ends_with('-') => depth -= 1,
                    _ => {}
                }
                if depth == 0 {
                    break;
                }
            }
            self.source[start..self.pos].to_string()
        } else {
            String::new()
        };
        self.trivia();
        self.expect("(")?;
        let mut params = Vec::new();
        loop {
            self.trivia();
            if self.eat(")") {
                break;
            }
            let span = self.span_at(self.pos);
            let mutable = self.keyword("mut");
            self.trivia();
            let name = self.name_without_separators().to_string();
            self.trivia();
            if name.is_empty() || !self.eat(":") {
                return Err(self.error("component parameters must be written `name: Type`"));
            }
            let ty = self.type_text()?;
            if ty.starts_with('&') || ty.starts_with("impl ") {
                return Err(Diagnostic::error(
                    format!("parameter `{name}` must have a named, owned type, not `{ty}`"),
                    span,
                ));
            }
            params.push(Param {
                name,
                mutable,
                ty,
                span,
            });
            self.eat(",");
        }
        self.trivia();
        let mut ret = None;
        if self.eat("->") {
            ret = Some(self.head(&["{", "where"], "a return type")?);
        }
        let mut where_clause = None;
        if self.rest().starts_with("where") {
            where_clause = Some(self.head(&["{"], "a where clause")?);
        }
        self.trivia();
        self.expect("{")?;
        let body = self.component_body(&name, span)?;
        self.expect("}")?;
        Ok(codegen::component(&Component {
            attrs,
            vis,
            name,
            generics,
            params,
            ret,
            where_clause,
            body: vec![Part::Rust(RustChunk { code: body, span })],
            span,
        }))
    }

    /// The body of a component. Elements written before a `<style scoped>`
    /// need its marker too, so a body with one is parsed a second time.
    fn component_body(&mut self, name: &str, span: Span) -> Parsed<String> {
        if self.component.is_some() {
            return Err(Diagnostic::error(
                "a #[component] cannot be defined inside another",
                span,
            ));
        }
        let start = self.pos;
        self.component = Some(Scope::default());
        let mut body = self.rust(&[])?;
        let css = self.component.take().unwrap_or_default().css;
        if !css.is_empty() {
            self.pos = start;
            self.component = Some(Scope {
                marker: Some(codegen::scoped::marker(name, &css)),
                css: Vec::new(),
            });
            body = self.rust(&[])?;
            self.component = None;
        }
        Ok(body)
    }

    /// A parameter type, up to the `,` or `)` after it.
    fn type_text(&mut self) -> Parsed<String> {
        self.trivia();
        let start = self.pos;
        let mut depth = 0i32;
        while let Some(ch) = self.rest().chars().next() {
            match ch {
                ',' | ')' if depth == 0 => {
                    return Ok(self.source[start..self.pos].trim().to_string());
                }
                '<' | '(' | '[' => depth += 1,
                '>' if self.source[..self.pos].ends_with('-') => {}
                '>' | ')' | ']' => depth -= 1,
                _ => {}
            }
            self.pos += ch.len_utf8();
        }
        Err(self.error("unterminated parameter list"))
    }
}

/// JSX whitespace rules: text on one line is kept as written; across lines,
/// each line is trimmed, blank ones dropped and the rest joined by a space.
fn collapse_text(raw: &str) -> Option<String> {
    let text = if raw.contains('\n') {
        let lines: Vec<&str> = raw.split('\n').collect();
        let last = lines.len() - 1;
        lines
            .iter()
            .enumerate()
            .map(|(i, line)| match i {
                0 => line.trim_end(),
                i if i == last => line.trim_start(),
                _ => line.trim(),
            })
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        raw.to_string()
    };
    (!text.is_empty()).then(|| decode_entities(&text))
}

/// The handful of HTML entities needed to write markup characters.
fn decode_entities(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lbrace;", "{")
        .replace("&rbrace;", "}")
        .replace("&nbsp;", "\u{a0}")
        .replace("&amp;", "&")
}
