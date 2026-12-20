//! The CSS abstract syntax tree every plugin works on.
//!
//! The tree deliberately mirrors PostCSS's node types — rules, at-rules,
//! declarations and comments — so a plugin written against one is easy to
//! port to the other. Every node carries the 1-based line and column where
//! it started in the source, for warnings and error messages.

/// A parsed stylesheet: an ordered list of top-level nodes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stylesheet {
    pub nodes: Vec<Node>,
}

impl Stylesheet {
    pub fn new(nodes: Vec<Node>) -> Self {
        Self { nodes }
    }

    /// Visit every node in the tree (depth-first, parents before children).
    pub fn walk(&self, visit: &mut impl FnMut(&Node)) {
        walk_nodes(&self.nodes, visit);
    }

    /// Visit every node mutably (depth-first, parents before children).
    pub fn walk_mut(&mut self, visit: &mut impl FnMut(&mut Node)) {
        walk_nodes_mut(&mut self.nodes, visit);
    }

    /// Visit every declaration in the tree, wherever it is nested.
    pub fn walk_declarations(&self, visit: &mut impl FnMut(&Declaration)) {
        self.walk(&mut |node| {
            if let Node::Declaration(decl) = node {
                visit(decl);
            }
        });
    }

    /// Visit every declaration mutably.
    pub fn walk_declarations_mut(&mut self, visit: &mut impl FnMut(&mut Declaration)) {
        self.walk_mut(&mut |node| {
            if let Node::Declaration(decl) = node {
                visit(decl);
            }
        });
    }
}

fn walk_nodes(nodes: &[Node], visit: &mut impl FnMut(&Node)) {
    for node in nodes {
        visit(node);
        match node {
            Node::Rule(rule) => walk_nodes(&rule.children, visit),
            Node::AtRule(at) => {
                if let Some(children) = &at.children {
                    walk_nodes(children, visit);
                }
            }
            Node::Declaration(_) | Node::Comment(_) => {}
        }
    }
}

fn walk_nodes_mut(nodes: &mut [Node], visit: &mut impl FnMut(&mut Node)) {
    for node in nodes {
        visit(node);
        match node {
            Node::Rule(rule) => walk_nodes_mut(&mut rule.children, visit),
            Node::AtRule(at) => {
                if let Some(children) = &mut at.children {
                    walk_nodes_mut(children, visit);
                }
            }
            Node::Declaration(_) | Node::Comment(_) => {}
        }
    }
}

/// One node of a stylesheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    Rule(Rule),
    AtRule(AtRule),
    Declaration(Declaration),
    Comment(Comment),
}

impl Node {
    pub fn line(&self) -> usize {
        match self {
            Node::Rule(n) => n.line,
            Node::AtRule(n) => n.line,
            Node::Declaration(n) => n.line,
            Node::Comment(n) => n.line,
        }
    }

    pub fn column(&self) -> usize {
        match self {
            Node::Rule(n) => n.column,
            Node::AtRule(n) => n.column,
            Node::Declaration(n) => n.column,
            Node::Comment(n) => n.column,
        }
    }

    pub fn as_rule(&self) -> Option<&Rule> {
        match self {
            Node::Rule(rule) => Some(rule),
            _ => None,
        }
    }

    pub fn as_at_rule(&self) -> Option<&AtRule> {
        match self {
            Node::AtRule(at) => Some(at),
            _ => None,
        }
    }

    pub fn as_declaration(&self) -> Option<&Declaration> {
        match self {
            Node::Declaration(decl) => Some(decl),
            _ => None,
        }
    }
}

/// A style rule: `selector { … }`. Children are declarations, comments and
/// (before the nesting plugin runs) nested rules and at-rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub selector: String,
    pub children: Vec<Node>,
    pub line: usize,
    pub column: usize,
}

impl Rule {
    pub fn new(selector: impl Into<String>, children: Vec<Node>) -> Self {
        Self {
            selector: selector.into(),
            children,
            line: 0,
            column: 0,
        }
    }

    /// The selector split on top-level commas.
    pub fn selectors(&self) -> Vec<String> {
        split_top_level(&self.selector, ',')
            .into_iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    }
}

/// An at-rule: `@name params;` or `@name params { … }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AtRule {
    /// Name without the `@`, e.g. `media`.
    pub name: String,
    pub params: String,
    /// `None` for the semicolon form (`@import …;`), `Some` for a block.
    pub children: Option<Vec<Node>>,
    pub line: usize,
    pub column: usize,
}

impl AtRule {
    pub fn new(name: impl Into<String>, params: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            params: params.into(),
            children: None,
            line: 0,
            column: 0,
        }
    }

    pub fn with_children(
        name: impl Into<String>,
        params: impl Into<String>,
        children: Vec<Node>,
    ) -> Self {
        Self {
            name: name.into(),
            params: params.into(),
            children: Some(children),
            line: 0,
            column: 0,
        }
    }
}

/// A declaration: `prop: value;` or `prop: value !important;`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declaration {
    pub prop: String,
    pub value: String,
    pub important: bool,
    pub line: usize,
    pub column: usize,
}

impl Declaration {
    pub fn new(prop: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            prop: prop.into(),
            value: value.into(),
            important: false,
            line: 0,
            column: 0,
        }
    }
}

/// A `/* … */` comment; `text` is the inside, without the delimiters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comment {
    pub text: String,
    pub line: usize,
    pub column: usize,
}

impl Comment {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            line: 0,
            column: 0,
        }
    }
}

/// Split on `separator` occurrences that sit outside strings, parentheses
/// and brackets.
pub(crate) fn split_top_level(input: &str, separator: char) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let mut start = 0;
    for (i, ch) in input.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match quote {
            Some(q) => {
                if ch == '\\' {
                    escaped = true;
                } else if ch == q {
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
