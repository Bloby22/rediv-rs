//! AST produced by the parser and consumed by codegen.
//!
//! Rust code remains *opaque* (source text): the compiler does not inspect it,
//! only copying it to the output. Markup (`<div>`) is converted into runtime calls.

use super::span::Span;

/// An entire `.rsx` file.
#[derive(Debug, Clone, Default)]
pub struct File {
    pub items: Vec<Item>,
}

#[derive(Debug, Clone)]
pub enum Item {
    /// Regular Rust code, copied unchanged.
    Rust(RustChunk),
    /// `#[component] fn Name(props) -> Element { ... }`
    Component(Component),
}

/// A piece of Rust code exactly as it appears in the source (including line breaks).
/// `span` points to the first character.
#[derive(Debug, Clone)]
pub struct RustChunk {
    pub code: String,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Component {
    /// Additional attributes above the function, for example `#[inline]` (without `#[component]`).
    pub attrs: Vec<String>,
    /// `""`, `"pub"`, `"pub(crate)"`, and so on.
    pub vis: String,
    pub name: String,
    /// Includes angle brackets, for example `<T: Display>`; empty when absent.
    pub generics: String,
    pub params: Vec<Param>,
    /// Return type without `->`. When absent, `Node` is used.
    pub ret: Option<String>,
    /// For example, `where T: Clone`.
    pub where_clause: Option<String>,
    /// Body without the outer curly braces.
    pub body: Vec<Part>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Param {
    pub name: String,
    pub mutable: bool,
    pub ty: String,
    pub span: Span,
}

/// A part of a component body.
#[derive(Debug, Clone)]
pub enum Part {
    Rust(RustChunk),
    /// Markup used as an expression. Multiple siblings form a fragment.
    Markup(Vec<Node>),
}

#[derive(Debug, Clone)]
pub enum Node {
    Element(Element),
    Component(ComponentCall),
    /// `"string literal"`
    Text(TextNode),
    /// `{rust expression}`
    Expr(ExprNode),
    /// `<>...</>`
    Fragment(Fragment),
    /// `{if cond { ... } else { ... }}`
    If(IfNode),
    /// `{for pat in iter key={k} { ... }}`
    For(ForNode),
    /// `{match x { pat => ... }}`
    Match(MatchNode),
    /// `<style>` / `<style scoped>`
    Style(StyleNode),
    /// `<script ...>...</script>`; the body is raw JavaScript text.
    Script(ScriptNode),
}

impl Node {
    pub fn span(&self) -> Span {
        match self {
            Node::Element(n) => n.span,
            Node::Component(n) => n.span,
            Node::Text(n) => n.span,
            Node::Expr(n) => n.span,
            Node::Fragment(n) => n.span,
            Node::If(n) => n.span,
            Node::For(n) => n.span,
            Node::Match(n) => n.span,
            Node::Style(n) => n.span,
            Node::Script(n) => n.span,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Element {
    pub tag: String,
    pub attrs: Vec<Attr>,
    pub children: Vec<Node>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct ComponentCall {
    /// `Counter` or `ui::Button`
    pub path: String,
    pub attrs: Vec<Attr>,
    pub children: Vec<Node>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum Attr {
    Named {
        name: String,
        value: AttrValue,
        span: Span,
    },
    /// `{..expr}`
    Spread { expr: String, span: Span },
}

#[derive(Debug, Clone)]
pub enum AttrValue {
    /// `<input disabled>`
    None,
    /// `class="a b"`: content without quotes and without Rust escaping.
    Str(String),
    /// `onclick={...}`: Rust expression.
    Expr(String),
}

#[derive(Debug, Clone)]
pub struct TextNode {
    /// Rust string literal exactly as written in the source, including quotes.
    pub literal: String,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct ExprNode {
    pub code: String,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Fragment {
    pub children: Vec<Node>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct IfNode {
    /// Condition without `if`; may be `let Some(x) = y`.
    pub cond: String,
    pub then: Vec<Node>,
    pub otherwise: Option<Else>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum Else {
    If(Box<IfNode>),
    Block(Vec<Node>),
}

#[derive(Debug, Clone)]
pub struct ForNode {
    pub pat: String,
    pub iter: String,
    pub key: Option<String>,
    pub body: Vec<Node>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct MatchNode {
    pub scrutinee: String,
    pub arms: Vec<Arm>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Arm {
    pub pat: String,
    pub guard: Option<String>,
    pub body: Vec<Node>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct ScriptNode {
    pub attrs: Vec<Attr>,
    /// Raw JavaScript between the tags, exactly as written. It is not
    /// parsed as markup or Rust, so `<` and braces stay untouched.
    pub code: String,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct StyleNode {
    pub css: String,
    pub scoped: bool,
    pub span: Span,
}

/// Helper constructors for tests and synthetic nodes.
pub mod build {
    use super::*;

    pub fn rust(code: &str) -> RustChunk {
        RustChunk {
            code: code.to_string(),
            span: Span::default(),
        }
    }
    pub fn rust_at(code: &str, line: u32) -> RustChunk {
        RustChunk {
            code: code.to_string(),
            span: Span::at(line, 1),
        }
    }
    pub fn element(tag: &str, attrs: Vec<Attr>, children: Vec<Node>) -> Node {
        Node::Element(Element {
            tag: tag.into(),
            attrs,
            children,
            span: Span::default(),
        })
    }
    pub fn call(path: &str, attrs: Vec<Attr>, children: Vec<Node>) -> Node {
        Node::Component(ComponentCall {
            path: path.into(),
            attrs,
            children,
            span: Span::default(),
        })
    }
    /// `lit` is a Rust literal including quotes: `text("\"hello\"")`.
    pub fn text(lit: &str) -> Node {
        Node::Text(TextNode {
            literal: lit.into(),
            span: Span::default(),
        })
    }
    pub fn expr(code: &str) -> Node {
        Node::Expr(ExprNode {
            code: code.into(),
            span: Span::default(),
        })
    }
    pub fn fragment(children: Vec<Node>) -> Node {
        Node::Fragment(Fragment {
            children,
            span: Span::default(),
        })
    }
    pub fn style(css: &str, scoped: bool) -> Node {
        Node::Style(StyleNode {
            css: css.into(),
            scoped,
            span: Span::default(),
        })
    }
    pub fn script(code: &str) -> Node {
        Node::Script(ScriptNode {
            attrs: vec![],
            code: code.into(),
            span: Span::default(),
        })
    }
    pub fn attr_str(name: &str, v: &str) -> Attr {
        Attr::Named {
            name: name.into(),
            value: AttrValue::Str(v.into()),
            span: Span::default(),
        }
    }
    pub fn attr_expr(name: &str, code: &str) -> Attr {
        Attr::Named {
            name: name.into(),
            value: AttrValue::Expr(code.into()),
            span: Span::default(),
        }
    }
    pub fn attr_flag(name: &str) -> Attr {
        Attr::Named {
            name: name.into(),
            value: AttrValue::None,
            span: Span::default(),
        }
    }
    pub fn spread(code: &str) -> Attr {
        Attr::Spread {
            expr: code.into(),
            span: Span::default(),
        }
    }
    pub fn param(name: &str, ty: &str) -> Param {
        Param {
            name: name.into(),
            mutable: false,
            ty: ty.into(),
            span: Span::default(),
        }
    }
    pub fn component(name: &str, params: Vec<Param>, body: Vec<Part>) -> Component {
        Component {
            attrs: vec![],
            vis: "pub".into(),
            name: name.into(),
            generics: String::new(),
            params,
            ret: Some("Element".into()),
            where_clause: None,
            body,
            span: Span::default(),
        }
    }
}
