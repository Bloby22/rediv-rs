use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=src/main.rsx");

    let source = fs::read_to_string("src/main.rsx").expect("failed to read the portfolio RSX source");
    let generated = compile_component(&source)
        .unwrap_or_else(|error| panic!("failed to compile src/main.rsx: {error}"));
    let output =
        PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is not set")).join("portfolio.rs");
    fs::write(output, generated).expect("failed to write generated portfolio component");
}

fn compile_component(source: &str) -> Result<String, String> {
    let start = source
        .find("<main")
        .ok_or_else(|| "expected a <main> root element".to_owned())?;
    let mut parser = Parser {
        source,
        position: start,
    };
    let expression = parser.element()?;
    let mut output = source[..start].replace("#[component]", "");
    output.push_str(&expression);
    output.push_str(&source[parser.position..]);
    Ok(output)
}

struct Parser<'a> {
    source: &'a str,
    position: usize,
}

impl Parser<'_> {
    fn element(&mut self) -> Result<String, String> {
        self.expect("<")?;
        let tag = self.identifier()?;
        let mut builder = format!("::rediv_sdk::runtime::runtime::el({tag:?})");
        let mut self_closing = false;

        loop {
            self.skip_whitespace();
            if self.consume("/>") {
                self_closing = true;
                break;
            }
            if self.consume(">") {
                break;
            }

            let name = self.identifier()?;
            self.skip_whitespace();
            if !self.consume("=") {
                builder.push_str(&format!(".bool_attr({name:?}, true)"));
                continue;
            }
            self.skip_whitespace();
            if self.consume("{") {
                self.position -= 1;
                let expression = self.braced_expression()?;
                let event = name.strip_prefix("on");
                if let Some(event) = event {
                    builder.push_str(&format!(".on({event:?}, {expression})"));
                } else {
                    builder.push_str(&format!(".attr({name:?}, {expression})"));
                }
            } else {
                let value = self.quoted_string()?;
                builder.push_str(&format!(".attr({name:?}, {value:?})"));
            }
        }

        if !self_closing {
            loop {
                self.skip_whitespace();
                if self.consume("</") {
                    let closing = self.identifier()?;
                    self.skip_whitespace();
                    self.expect(">")?;
                    if closing != tag {
                        return Err(format!("expected </{tag}>, found </{closing}>"));
                    }
                    break;
                }
                if self.starts_with("<") {
                    let child = self.element()?;
                    builder.push_str(&format!(".child({child})"));
                } else if self.starts_with("{") {
                    let expression = self.braced_expression()?;
                    builder.push_str(&format!(".child({expression})"));
                } else {
                    let text = self.text();
                    if !text.trim().is_empty() {
                        builder.push_str(&format!(".child({:?})", text.trim()));
                    }
                }
            }
        }

        Ok(format!("{builder}.build()"))
    }

    fn identifier(&mut self) -> Result<String, String> {
        let start = self.position;
        while let Some(byte) = self.source.as_bytes().get(self.position) {
            if byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b':') {
                self.position += 1;
            } else {
                break;
            }
        }
        if start == self.position {
            Err(format!("expected a name at byte {}", self.position))
        } else {
            Ok(self.source[start..self.position].to_owned())
        }
    }

    fn quoted_string(&mut self) -> Result<String, String> {
        let quote = self
            .source
            .as_bytes()
            .get(self.position)
            .copied()
            .ok_or_else(|| "expected an attribute value".to_owned())?;
        if quote != b'"' && quote != b'\'' {
            return Err(format!("expected a quoted value at byte {}", self.position));
        }
        self.position += 1;
        let start = self.position;
        while let Some(byte) = self.source.as_bytes().get(self.position) {
            if *byte == quote {
                let value = self.source[start..self.position].to_owned();
                self.position += 1;
                return Ok(value);
            }
            self.position += 1;
        }
        Err("unterminated quoted attribute".to_owned())
    }

    fn braced_expression(&mut self) -> Result<String, String> {
        self.expect("{")?;
        let start = self.position;
        let mut depth = 1;
        let mut quote = None;
        let mut escaped = false;

        while let Some(byte) = self.source.as_bytes().get(self.position).copied() {
            self.position += 1;
            if let Some(active_quote) = quote {
                if escaped {
                    escaped = false;
                } else if byte == b'\\' {
                    escaped = true;
                } else if byte == active_quote {
                    quote = None;
                }
                continue;
            }
            match byte {
                b'"' | b'\'' => quote = Some(byte),
                b'{' => depth += 1,
                b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(self.source[start..self.position - 1].trim().to_owned());
                    }
                }
                _ => {}
            }
        }
        Err("unterminated braced expression".to_owned())
    }

    fn text(&mut self) -> String {
        let start = self.position;
        while self.position < self.source.len() && !self.starts_with("<") && !self.starts_with("{")
        {
            let character = self.source[self.position..]
                .chars()
                .next()
                .expect("position is within the source");
            self.position += character.len_utf8();
        }
        self.source[start..self.position].to_owned()
    }

    fn skip_whitespace(&mut self) {
        while self
            .source
            .as_bytes()
            .get(self.position)
            .is_some_and(u8::is_ascii_whitespace)
        {
            self.position += 1;
        }
    }

    fn starts_with(&self, value: &str) -> bool {
        self.source[self.position..].starts_with(value)
    }

    fn consume(&mut self, value: &str) -> bool {
        if self.starts_with(value) {
            self.position += value.len();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, value: &str) -> Result<(), String> {
        if self.consume(value) {
            Ok(())
        } else {
            Err(format!("expected `{value}` at byte {}", self.position))
        }
    }
}
