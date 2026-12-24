//! Expression parsing: SassScript values, operators, lists, maps, calls
//! and `#{…}` interpolation templates.

use crate::ast::{Expr, Template, TemplatePart};
use crate::error::Error;
use crate::value::{Color, Separator, named_color};

/// Parse a whole expression (a declaration value, a condition, …).
pub fn parse_expr(input: &str) -> Result<Expr, Error> {
    let mut parser = ExprParser::new(input)?;
    let expr = parser.parse_comma_list()?;
    parser.expect_end()?;
    Ok(expr)
}

/// Parse a selector/params template, splitting out `#{…}` holes.
pub fn parse_template(input: &str) -> Result<Template, Error> {
    parse_template_inner(input, false)
}

/// Like [`parse_template`], but bare `$variable` references are holes too
/// (used inside raw CSS functions such as `calc(100% - $gap)`).
pub fn parse_raw_template(input: &str) -> Result<Template, Error> {
    parse_template_inner(input, true)
}

fn parse_template_inner(input: &str, dollar_vars: bool) -> Result<Template, Error> {
    let mut parts = Vec::new();
    let mut text = String::new();
    let bytes = input.as_bytes();
    let mut i = 0;
    let mut quote: Option<u8> = None;
    while i < bytes.len() {
        if quote.is_none() && input[i..].starts_with("#{") {
            let inner_start = i + 2;
            let mut depth = 1i32;
            let mut j = inner_start;
            let mut inner_quote: Option<u8> = None;
            while j < bytes.len() && depth > 0 {
                match inner_quote {
                    Some(q) => {
                        if bytes[j] == q {
                            inner_quote = None;
                        }
                    }
                    None => match bytes[j] {
                        b'"' | b'\'' => inner_quote = Some(bytes[j]),
                        b'{' => depth += 1,
                        b'}' => depth -= 1,
                        _ => {}
                    },
                }
                if depth > 0 {
                    j += 1;
                }
            }
            if depth != 0 {
                return Err(Error::message("unterminated interpolation"));
            }
            if !text.is_empty() {
                parts.push(TemplatePart::Text(std::mem::take(&mut text)));
            }
            parts.push(TemplatePart::Expr(parse_expr(&input[inner_start..j])?));
            i = j + 1;
            continue;
        }
        if dollar_vars && quote.is_none() && bytes[i] == b'$' {
            let end = ident_end(input, i + 1);
            if end > i + 1 {
                if !text.is_empty() {
                    parts.push(TemplatePart::Text(std::mem::take(&mut text)));
                }
                parts.push(TemplatePart::Expr(Expr::Var {
                    namespace: None,
                    name: input[i + 1..end].to_string(),
                }));
                i = end;
                continue;
            }
        }
        let len = utf8_len(bytes[i]);
        let ch = &input[i..i + len];
        match quote {
            Some(q) => {
                if bytes[i] == q {
                    quote = None;
                }
            }
            None => {
                if bytes[i] == b'"' || bytes[i] == b'\'' {
                    quote = Some(bytes[i]);
                }
            }
        }
        text.push_str(ch);
        i += len;
    }
    if !text.is_empty() || parts.is_empty() {
        parts.push(TemplatePart::Text(text));
    }
    Ok(Template(parts))
}

pub(crate) fn ident_end(input: &str, start: usize) -> usize {
    let bytes = input.as_bytes();
    let mut i = start;
    while i < bytes.len()
        && (bytes[i].is_ascii_alphanumeric()
            || bytes[i] == b'-'
            || bytes[i] == b'_'
            || bytes[i] >= 0x80)
    {
        i += utf8_len(bytes[i]);
    }
    i
}

pub(crate) fn utf8_len(first: u8) -> usize {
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

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(f64, String),
    Ident(String),
    Var(String),
    Str(Vec<TemplatePart>, bool),
    Color(Color),
    Symbol(String),
    Interpolation(Box<Expr>),
    Eof,
}

#[derive(Debug, Clone)]
struct Spanned {
    token: Token,
    space_before: bool,
    start: usize,
}

type CallArgs = (Vec<Expr>, Vec<(String, Expr)>);

struct ExprParser<'a> {
    input: &'a str,
    tokens: Vec<Spanned>,
    pos: usize,
    depth: usize,
}

/// Deepest allowed nesting of parentheses, brackets and unary operators.
const MAX_NESTING: usize = 64;

const RAW_FUNCTIONS: [&str; 6] = ["calc", "var", "env", "url", "attr", "counter"];

impl<'a> ExprParser<'a> {
    fn new(input: &'a str) -> Result<Self, Error> {
        Ok(Self {
            input,
            tokens: tokenize(input)?,
            pos: 0,
            depth: 0,
        })
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.pos.min(self.tokens.len() - 1)].token
    }

    fn peek_at(&self, offset: usize) -> &Token {
        &self.tokens[(self.pos + offset).min(self.tokens.len() - 1)].token
    }

    fn spanned(&self) -> &Spanned {
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }

    fn next(&mut self) -> Token {
        let token = self.peek().clone();
        if self.pos < self.tokens.len() - 1 {
            self.pos += 1;
        }
        token
    }

    fn eat_symbol(&mut self, symbol: &str) -> bool {
        if matches!(self.peek(), Token::Symbol(s) if s == symbol) {
            self.next();
            true
        } else {
            false
        }
    }

    fn expect_symbol(&mut self, symbol: &str) -> Result<(), Error> {
        if self.eat_symbol(symbol) {
            Ok(())
        } else {
            Err(Error::message(format!(
                "expected {symbol}, got {:?}",
                self.peek()
            )))
        }
    }

    fn expect_end(&self) -> Result<(), Error> {
        if matches!(self.peek(), Token::Eof) {
            Ok(())
        } else {
            Err(Error::message(format!(
                "unexpected {:?} in expression",
                self.peek()
            )))
        }
    }

    fn parse_comma_list(&mut self) -> Result<Expr, Error> {
        let first = self.parse_space_list()?;
        self.finish_comma_list(first)
    }

    /// The rest of a comma list whose first item is already parsed.
    fn finish_comma_list(&mut self, first: Expr) -> Result<Expr, Error> {
        if !matches!(self.peek(), Token::Symbol(s) if s == ",") {
            return Ok(first);
        }
        let mut items = vec![first];
        while self.eat_symbol(",") {
            if matches!(self.peek(), Token::Symbol(s) if s == ")" || s == "]")
                || matches!(self.peek(), Token::Eof)
            {
                break;
            }
            items.push(self.parse_space_list()?);
        }
        Ok(Expr::List(items, Separator::Comma))
    }

    fn parse_space_list(&mut self) -> Result<Expr, Error> {
        let first = self.parse_or()?;
        let mut items = vec![first];
        while self.starts_primary() {
            items.push(self.parse_or()?);
        }
        if items.len() == 1 {
            Ok(items.pop().unwrap())
        } else {
            Ok(Expr::List(items, Separator::Space))
        }
    }

    fn starts_primary(&self) -> bool {
        match self.peek() {
            Token::Number(..) | Token::Str(..) | Token::Color(_) | Token::Var(_) => true,
            Token::Interpolation(_) => true,
            Token::Ident(name) => name != "and" && name != "or",
            Token::Symbol(s) => {
                if s == "(" || s == "[" {
                    return true;
                }
                // `0 -10px` is a list, `0 - 10px` is subtraction.
                if (s == "-" || s == "+") && self.spanned().space_before {
                    let next = &self.tokens[(self.pos + 1).min(self.tokens.len() - 1)];
                    return !next.space_before
                        && matches!(next.token, Token::Number(..) | Token::Var(_));
                }
                false
            }
            Token::Eof => false,
        }
    }

    fn parse_or(&mut self) -> Result<Expr, Error> {
        let mut left = self.parse_and()?;
        while matches!(self.peek(), Token::Ident(n) if n == "or") {
            self.next();
            let right = self.parse_and()?;
            left = Expr::Binary(Box::new(left), "or".into(), Box::new(right));
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expr, Error> {
        let mut left = self.parse_equality()?;
        while matches!(self.peek(), Token::Ident(n) if n == "and") {
            self.next();
            let right = self.parse_equality()?;
            left = Expr::Binary(Box::new(left), "and".into(), Box::new(right));
        }
        Ok(left)
    }

    fn parse_equality(&mut self) -> Result<Expr, Error> {
        let mut left = self.parse_comparison()?;
        loop {
            let op = match self.peek() {
                Token::Symbol(s) if s == "==" || s == "!=" => s.clone(),
                _ => break,
            };
            self.next();
            let right = self.parse_comparison()?;
            left = Expr::Binary(Box::new(left), op, Box::new(right));
        }
        Ok(left)
    }

    fn parse_comparison(&mut self) -> Result<Expr, Error> {
        let mut left = self.parse_additive()?;
        loop {
            let op = match self.peek() {
                Token::Symbol(s) if ["<", ">", "<=", ">="].contains(&s.as_str()) => s.clone(),
                _ => break,
            };
            self.next();
            let right = self.parse_additive()?;
            left = Expr::Binary(Box::new(left), op, Box::new(right));
        }
        Ok(left)
    }

    fn parse_additive(&mut self) -> Result<Expr, Error> {
        let mut left = self.parse_multiplicative()?;
        loop {
            let op = match self.peek() {
                Token::Symbol(s) if s == "+" || s == "-" => {
                    // List form `0 -10px`: handled by the space list.
                    if self.spanned().space_before {
                        let next = &self.tokens[(self.pos + 1).min(self.tokens.len() - 1)];
                        if !next.space_before
                            && matches!(next.token, Token::Number(..) | Token::Var(_))
                        {
                            break;
                        }
                    }
                    s.clone()
                }
                _ => break,
            };
            self.next();
            let right = self.parse_multiplicative()?;
            left = Expr::Binary(Box::new(left), op, Box::new(right));
        }
        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> Result<Expr, Error> {
        let mut left = self.parse_unary()?;
        loop {
            let op = match self.peek() {
                Token::Symbol(s) if s == "*" || s == "%" => s.clone(),
                Token::Symbol(s) if s == "/" => {
                    if self.is_division(&left) {
                        "/".to_string()
                    } else {
                        // Slash-separated list, e.g. font: 12px/1.5.
                        self.next();
                        let right = self.parse_unary()?;
                        left = match left {
                            Expr::List(mut items, Separator::Slash) => {
                                items.push(right);
                                Expr::List(items, Separator::Slash)
                            }
                            other => Expr::List(vec![other, right], Separator::Slash),
                        };
                        continue;
                    }
                }
                _ => break,
            };
            self.next();
            let right = self.parse_unary()?;
            left = Expr::Binary(Box::new(left), op, Box::new(right));
        }
        Ok(left)
    }

    /// Sass treats `/` as division only with spaces around it or when an
    /// operand comes from a variable, call or parentheses.
    fn is_division(&self, left: &Expr) -> bool {
        let slash = self.spanned();
        let next = &self.tokens[(self.pos + 1).min(self.tokens.len() - 1)];
        if slash.space_before && next.space_before {
            return true;
        }
        let dynamic = |expr: &Expr| {
            matches!(
                expr,
                Expr::Var { .. }
                    | Expr::Call { .. }
                    | Expr::Paren(_)
                    | Expr::Binary(..)
                    | Expr::Interpolation(_)
            )
        };
        dynamic(left)
            || matches!(next.token, Token::Var(_) | Token::Interpolation(_))
            || (matches!(next.token, Token::Ident(_))
                && matches!(self.peek_at(2), Token::Symbol(s) if s == "("))
    }

    fn parse_unary(&mut self) -> Result<Expr, Error> {
        // Every nested expression passes through here.
        if self.depth >= MAX_NESTING {
            return Err(Error::message("expression nested too deeply"));
        }
        self.depth += 1;
        let result = self.parse_unary_nested();
        self.depth -= 1;
        result
    }

    fn parse_unary_nested(&mut self) -> Result<Expr, Error> {
        match self.peek().clone() {
            Token::Symbol(s) if s == "-" || s == "+" => {
                self.next();
                let inner = self.parse_unary()?;
                if s == "+" {
                    Ok(inner)
                } else {
                    Ok(Expr::Unary("-".into(), Box::new(inner)))
                }
            }
            Token::Ident(name) if name == "not" => {
                self.next();
                Ok(Expr::Unary("not".into(), Box::new(self.parse_unary()?)))
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Result<Expr, Error> {
        let spanned = self.spanned().clone();
        match self.next() {
            Token::Number(value, unit) => Ok(Expr::Number(value, unit)),
            Token::Str(parts, quoted) => Ok(Expr::Str(parts, quoted)),
            Token::Color(color) => Ok(Expr::Color(color)),
            Token::Interpolation(expr) => Ok(Expr::Interpolation(expr)),
            Token::Var(name) => Ok(Expr::Var {
                namespace: None,
                name,
            }),
            Token::Ident(name) => self.parse_ident(name, spanned),
            Token::Symbol(s) if s == "(" => self.parse_paren(),
            Token::Symbol(s) if s == "[" => {
                let inner = self.parse_comma_list()?;
                self.expect_symbol("]")?;
                Ok(inner)
            }
            other => Err(Error::message(format!("expected a value, got {other:?}"))),
        }
    }

    fn parse_ident(&mut self, name: String, spanned: Spanned) -> Result<Expr, Error> {
        // Namespace access: ns.$var or ns.function(…)
        if matches!(self.peek(), Token::Symbol(s) if s == ".") && !self.spanned().space_before {
            match self.peek_at(1).clone() {
                Token::Var(var) => {
                    self.next();
                    self.next();
                    return Ok(Expr::Var {
                        namespace: Some(name),
                        name: var,
                    });
                }
                Token::Ident(member) => {
                    self.next();
                    self.next();
                    if matches!(self.peek(), Token::Symbol(s) if s == "(") {
                        let (args, kwargs) = self.parse_call_args()?;
                        return Ok(Expr::Call {
                            namespace: Some(name),
                            name: member,
                            args,
                            kwargs,
                        });
                    }
                    return Err(Error::message(format!(
                        "expected a function call after {name}.{member}"
                    )));
                }
                _ => {}
            }
        }

        if matches!(self.peek(), Token::Symbol(s) if s == "(") && !self.spanned().space_before {
            if RAW_FUNCTIONS.contains(&name.as_str()) {
                // Capture the raw body between the parentheses.
                let open = self.spanned().start;
                let mut depth = 0i32;
                let mut end = open;
                for (i, ch) in self.input[open..].char_indices() {
                    match ch {
                        '(' => depth += 1,
                        ')' => {
                            depth -= 1;
                            if depth == 0 {
                                end = open + i;
                                break;
                            }
                        }
                        _ => {}
                    }
                }
                let body = self.input[open + 1..end].to_string();
                while self.spanned().start <= end && !matches!(self.peek(), Token::Eof) {
                    self.next();
                }
                return Ok(Expr::RawCall {
                    name,
                    body: parse_raw_template(body.trim())?,
                });
            }
            let (args, kwargs) = self.parse_call_args()?;
            return Ok(Expr::Call {
                namespace: None,
                name,
                args,
                kwargs,
            });
        }

        let _ = spanned;
        match name.as_str() {
            "true" => Ok(Expr::Bool(true)),
            "false" => Ok(Expr::Bool(false)),
            "null" => Ok(Expr::Null),
            _ => match named_color(&name) {
                Some(color) => Ok(Expr::Color(color)),
                None => Ok(Expr::Str(vec![TemplatePart::Text(name)], false)),
            },
        }
    }

    fn parse_call_args(&mut self) -> Result<CallArgs, Error> {
        self.expect_symbol("(")?;
        let mut args = Vec::new();
        let mut kwargs = Vec::new();
        if self.eat_symbol(")") {
            return Ok((args, kwargs));
        }
        loop {
            // Keyword argument: $name: value
            if let Token::Var(name) = self.peek().clone() {
                if matches!(self.peek_at(1), Token::Symbol(s) if s == ":") {
                    self.next();
                    self.next();
                    let value = self.parse_space_list()?;
                    kwargs.push((name, value));
                } else {
                    args.push(self.parse_space_list()?);
                }
            } else {
                args.push(self.parse_space_list()?);
            }
            // Argument splat: $list...
            if self.eat_symbol("...") {
                if let Some(last) = args.pop() {
                    args.push(Expr::Unary("...".into(), Box::new(last)));
                }
            }
            if self.eat_symbol(")") {
                break;
            }
            self.expect_symbol(",")?;
            if self.eat_symbol(")") {
                break;
            }
        }
        Ok((args, kwargs))
    }

    fn parse_paren(&mut self) -> Result<Expr, Error> {
        if self.eat_symbol(")") {
            return Ok(Expr::List(Vec::new(), Separator::Comma));
        }
        // Parse the first item once: parsing it again after a lookahead
        // would double the work at every level of nesting.
        let first = self.parse_space_list()?;
        if self.eat_symbol(":") {
            // A map: (key: value, …)
            let value = self.parse_space_list()?;
            let mut pairs = vec![(first, value)];
            while self.eat_symbol(",") {
                if self.eat_symbol(")") {
                    return Ok(Expr::Map(pairs));
                }
                let key = self.parse_space_list()?;
                self.expect_symbol(":")?;
                let value = self.parse_space_list()?;
                pairs.push((key, value));
            }
            self.expect_symbol(")")?;
            return Ok(Expr::Map(pairs));
        }
        let inner = self.finish_comma_list(first)?;
        self.expect_symbol(")")?;
        Ok(Expr::Paren(Box::new(inner)))
    }
}

fn tokenize(input: &str) -> Result<Vec<Spanned>, Error> {
    let bytes = input.as_bytes();
    let mut tokens = Vec::new();
    let mut i = 0;
    let mut space_before = false;
    while i < bytes.len() {
        let byte = bytes[i];
        if byte.is_ascii_whitespace() {
            space_before = true;
            i += 1;
            continue;
        }
        // Comments inside values.
        if input[i..].starts_with("//") {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            space_before = true;
            continue;
        }
        if input[i..].starts_with("/*") {
            match input[i + 2..].find("*/") {
                Some(end) => i += 2 + end + 2,
                None => return Err(Error::message("unterminated comment")),
            }
            space_before = true;
            continue;
        }
        let start = i;
        let token = if input[i..].starts_with("#{") {
            let mut depth = 1i32;
            let mut j = i + 2;
            while j < bytes.len() && depth > 0 {
                match bytes[j] {
                    b'{' => depth += 1,
                    b'}' => depth -= 1,
                    _ => {}
                }
                if depth > 0 {
                    j += 1;
                }
            }
            if depth != 0 {
                return Err(Error::message("unterminated interpolation"));
            }
            let expr = parse_expr(&input[i + 2..j])?;
            i = j + 1;
            Token::Interpolation(Box::new(expr))
        } else if byte == b'$' {
            let end = ident_end(input, i + 1);
            if end == i + 1 {
                return Err(Error::message("expected a variable name after $"));
            }
            let name = input[i + 1..end].to_string();
            i = end;
            Token::Var(name)
        } else if byte == b'"' || byte == b'\'' {
            let quote = byte;
            let mut j = i + 1;
            let mut text = String::new();
            loop {
                if j >= bytes.len() {
                    return Err(Error::message("unterminated string"));
                }
                if bytes[j] == b'\\' && j + 1 < bytes.len() {
                    text.push(bytes[j + 1] as char);
                    j += 2;
                } else if bytes[j] == quote {
                    break;
                } else {
                    let len = utf8_len(bytes[j]);
                    text.push_str(&input[j..j + len]);
                    j += len;
                }
            }
            i = j + 1;
            Token::Str(parse_template(&text)?.0, true)
        } else if byte == b'#' && bytes.get(i + 1).is_some_and(|b| b.is_ascii_hexdigit()) {
            let mut end = i + 1;
            while end < bytes.len() && bytes[end].is_ascii_hexdigit() {
                end += 1;
            }
            let text = &input[i..end];
            i = end;
            match Color::from_hex(text) {
                Some(color) => Token::Color(color),
                // Not a colour (e.g. an id selector in a value): keep raw.
                None => Token::Str(vec![TemplatePart::Text(text.to_string())], false),
            }
        } else if byte.is_ascii_digit()
            || (byte == b'.' && bytes.get(i + 1).is_some_and(u8::is_ascii_digit))
        {
            let mut end = i;
            while end < bytes.len() && (bytes[end].is_ascii_digit() || bytes[end] == b'.') {
                end += 1;
            }
            // Scientific notation.
            if end < bytes.len()
                && (bytes[end] == b'e' || bytes[end] == b'E')
                && bytes
                    .get(end + 1)
                    .is_some_and(|b| b.is_ascii_digit() || *b == b'-' || *b == b'+')
            {
                end += 1;
                if bytes[end] == b'-' || bytes[end] == b'+' {
                    end += 1;
                }
                while end < bytes.len() && bytes[end].is_ascii_digit() {
                    end += 1;
                }
            }
            let number: f64 = input[i..end]
                .parse()
                .map_err(|_| Error::message(format!("invalid number {}", &input[i..end])))?;
            let unit_start = end;
            while end < bytes.len() && (bytes[end].is_ascii_alphabetic() || bytes[end] == b'%') {
                end += 1;
            }
            let unit = input[unit_start..end].to_string();
            i = end;
            Token::Number(number, unit)
        } else if byte.is_ascii_alphabetic()
            || byte == b'_'
            || byte >= 0x80
            || (byte == b'-'
                && bytes
                    .get(i + 1)
                    .is_some_and(|b| b.is_ascii_alphabetic() || *b == b'_' || *b == b'-'))
        {
            let end = ident_end(input, i);
            let name = input[i..end].to_string();
            i = end;
            Token::Ident(name)
        } else {
            let rest = &input[i..];
            let symbol = ["==", "!=", "<=", ">=", "..."]
                .into_iter()
                .find(|s| rest.starts_with(s))
                .map(str::to_string)
                .unwrap_or_else(|| (byte as char).to_string());
            i += symbol.len();
            Token::Symbol(symbol)
        };
        tokens.push(Spanned {
            token,
            space_before,
            start,
        });
        space_before = false;
    }
    tokens.push(Spanned {
        token: Token::Eof,
        space_before,
        start: input.len(),
    });
    Ok(tokens)
}
