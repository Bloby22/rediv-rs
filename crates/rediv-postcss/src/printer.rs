//! Printing a [`Stylesheet`] back to CSS, pretty or minified.

use crate::ast::{Node, Stylesheet};

/// Output options for [`print`] and the processor.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Options {
    /// Minified output: no indentation, minimal whitespace, comments dropped.
    pub minify: bool,
}

impl Options {
    pub fn pretty() -> Self {
        Self { minify: false }
    }

    pub fn minified() -> Self {
        Self { minify: true }
    }
}

/// Print a stylesheet with the given options.
pub fn print(sheet: &Stylesheet, options: Options) -> String {
    let mut out = String::new();
    print_nodes(&sheet.nodes, 0, options, &mut out);
    if !options.minify && !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

fn print_nodes(nodes: &[Node], indent: usize, options: Options, out: &mut String) {
    for node in nodes {
        print_node(node, indent, options, out);
    }
}

fn pad(indent: usize, options: Options, out: &mut String) {
    if !options.minify {
        for _ in 0..indent {
            out.push_str("  ");
        }
    }
}

fn newline(options: Options, out: &mut String) {
    if !options.minify {
        out.push('\n');
    }
}

fn print_node(node: &Node, indent: usize, options: Options, out: &mut String) {
    match node {
        Node::Comment(comment) => {
            if options.minify {
                return;
            }
            pad(indent, options, out);
            out.push_str("/*");
            out.push_str(&comment.text);
            out.push_str("*/");
            newline(options, out);
        }
        Node::Declaration(decl) => {
            pad(indent, options, out);
            out.push_str(&decl.prop);
            out.push(':');
            if !options.minify {
                out.push(' ');
            }
            out.push_str(&format_value(&decl.value, options));
            if decl.important {
                out.push_str(if options.minify {
                    "!important"
                } else {
                    " !important"
                });
            }
            out.push(';');
            newline(options, out);
        }
        Node::Rule(rule) => {
            pad(indent, options, out);
            out.push_str(&format_selector(&rule.selector, options));
            if options.minify {
                out.push('{');
                print_nodes(&rule.children, indent + 1, options, out);
                // Drop the semicolon before } when minifying.
                if out.ends_with(';') {
                    out.pop();
                }
                out.push('}');
            } else {
                out.push_str(" {\n");
                print_nodes(&rule.children, indent + 1, options, out);
                pad(indent, options, out);
                out.push_str("}\n");
            }
        }
        Node::AtRule(at) => {
            pad(indent, options, out);
            out.push('@');
            out.push_str(&at.name);
            if !at.params.is_empty() {
                // `@media(` needs no space; `@media screen` does.
                if !options.minify || !at.params.starts_with('(') {
                    out.push(' ');
                }
                out.push_str(&format_params(&at.params, options));
            }
            match &at.children {
                None => {
                    out.push(';');
                    newline(options, out);
                }
                Some(children) => {
                    if options.minify {
                        out.push('{');
                        print_nodes(children, indent + 1, options, out);
                        if out.ends_with(';') {
                            out.pop();
                        }
                        out.push('}');
                    } else {
                        out.push_str(" {\n");
                        print_nodes(children, indent + 1, options, out);
                        pad(indent, options, out);
                        out.push_str("}\n");
                    }
                }
            }
        }
    }
}

/// Whitespace-normalise outside strings. In minified mode also tighten
/// around the given punctuation characters.
fn tighten(input: &str, options: Options, punctuation: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let chars = input.chars();
    let mut pending_space = false;
    for ch in chars {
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
                    pending_space = true;
                    continue;
                }
                if pending_space && !out.is_empty() {
                    let prev = out.chars().last().unwrap();
                    // The space after `)` or before `(` separates tokens
                    // (`url(a) red`, `and (…)`), so it has to stay.
                    let drop = options.minify
                        && ((prev != ')' && punctuation.contains(prev))
                            || (ch != '(' && punctuation.contains(ch)));
                    if !drop {
                        out.push(' ');
                    }
                }
                pending_space = false;
                if ch == '"' || ch == '\'' {
                    quote = Some(ch);
                }
                out.push(ch);
            }
        }
    }
    out
}

fn format_selector(selector: &str, options: Options) -> String {
    tighten(selector, options, ",>+~")
}

fn format_params(params: &str, options: Options) -> String {
    tighten(params, options, ",:")
}

fn format_value(value: &str, options: Options) -> String {
    // Keep spaces around + and - so calc() stays valid.
    tighten(value, options, ",/()")
}
