//! The SCSS abstract syntax tree.

use crate::value::Separator;

/// A text template with `#{…}` interpolation holes, used for selectors,
/// property names, media queries and raw CSS function bodies.
#[derive(Debug, Clone, PartialEq)]
pub struct Template(pub Vec<TemplatePart>);

#[derive(Debug, Clone, PartialEq)]
pub enum TemplatePart {
    Text(String),
    Expr(Expr),
}

impl Template {
    pub fn plain(text: impl Into<String>) -> Self {
        Template(vec![TemplatePart::Text(text.into())])
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Param {
    pub name: String,
    pub default: Option<Expr>,
    pub rest: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    VarDecl {
        name: String,
        value: Expr,
        default: bool,
        global: bool,
        line: usize,
        column: usize,
    },
    Declaration {
        prop: Template,
        value: Expr,
        important: bool,
        line: usize,
        column: usize,
    },
    Rule {
        selector: Template,
        body: Vec<Stmt>,
        line: usize,
        column: usize,
    },
    MixinDef {
        name: String,
        params: Vec<Param>,
        body: Vec<Stmt>,
    },
    FunctionDef {
        name: String,
        params: Vec<Param>,
        body: Vec<Stmt>,
    },
    Include {
        namespace: Option<String>,
        name: String,
        args: Vec<Expr>,
        kwargs: Vec<(String, Expr)>,
        content: Option<Vec<Stmt>>,
        line: usize,
        column: usize,
    },
    Content,
    Return(Expr),
    If {
        branches: Vec<(Option<Expr>, Vec<Stmt>)>,
    },
    For {
        var: String,
        from: Expr,
        to: Expr,
        inclusive: bool,
        body: Vec<Stmt>,
    },
    Each {
        vars: Vec<String>,
        list: Expr,
        body: Vec<Stmt>,
    },
    While {
        condition: Expr,
        body: Vec<Stmt>,
    },
    Import {
        /// Raw params, e.g. `"theme"` or `url(x.css) screen`.
        params: String,
        line: usize,
        column: usize,
    },
    Use {
        path: String,
        namespace: Option<String>,
        /// `as *`
        star: bool,
        config: Vec<(String, Expr)>,
        line: usize,
        column: usize,
    },
    Extend {
        selector: Template,
        optional: bool,
        line: usize,
        column: usize,
    },
    /// `@media`, `@supports`, `@keyframes`, `@font-face`, … — anything not
    /// handled above. `body: None` is the semicolon form.
    AtRule {
        name: String,
        params: Template,
        body: Option<Vec<Stmt>>,
        line: usize,
        column: usize,
    },
    Comment(String),
    Debug(Expr),
    Warn(Expr),
    Error(Expr),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Number(f64, String),
    /// String with interpolation parts; `quoted` keeps the quotes in CSS.
    Str(Vec<TemplatePart>, bool),
    Color(crate::value::Color),
    Bool(bool),
    Null,
    Var {
        namespace: Option<String>,
        name: String,
    },
    List(Vec<Expr>, Separator),
    Map(Vec<(Expr, Expr)>),
    Binary(Box<Expr>, String, Box<Expr>),
    Unary(String, Box<Expr>),
    Call {
        namespace: Option<String>,
        name: String,
        args: Vec<Expr>,
        kwargs: Vec<(String, Expr)>,
    },
    /// A plain CSS function whose body is kept raw (`calc`, `var`, `url`,
    /// `min`/`max`/`clamp` with mixed units, …). Variables and
    /// interpolation inside are still substituted.
    RawCall {
        name: String,
        body: Template,
    },
    Interpolation(Box<Expr>),
    Paren(Box<Expr>),
}
