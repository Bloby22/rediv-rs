//! Evaluation: statements + expressions in, flat CSS nodes out.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::ast::{Expr, Param, Stmt, Template, TemplatePart};
use crate::error::Error;
use crate::functions::call_builtin;
use crate::parser::{parse, split_top_level};
use crate::value::{Separator, Value, binary_op};

#[derive(Debug, Clone, PartialEq)]
pub enum CssNode {
    Rule {
        selectors: Vec<String>,
        declarations: Vec<(String, String, bool)>,
    },
    AtRule {
        name: String,
        params: String,
        children: Vec<CssNode>,
    },
    Declaration(String, String, bool),
    Statement(String),
    Comment(String),
}

#[derive(Clone)]
struct Callable {
    params: Vec<Param>,
    body: Vec<Stmt>,
    home: Rc<RefCell<Module>>,
}

#[derive(Default)]
struct Module {
    vars: HashMap<String, Value>,
    configured: Vec<String>,
    mixins: HashMap<String, Callable>,
    functions: HashMap<String, Callable>,
    namespaces: HashMap<String, Rc<RefCell<Module>>>,
}

#[derive(Clone)]
struct Env {
    module: Rc<RefCell<Module>>,
    scopes: Vec<HashMap<String, Value>>,
    source: String,
}

impl Env {
    fn root(source: &str) -> Self {
        Self {
            module: Rc::new(RefCell::new(Module::default())),
            scopes: Vec::new(),
            source: source.to_string(),
        }
    }

    fn lookup(&self, name: &str) -> Option<Value> {
        for scope in self.scopes.iter().rev() {
            if let Some(value) = scope.get(name) {
                return Some(value.clone());
            }
        }
        self.module.borrow().vars.get(name).cloned()
    }

    fn set(&mut self, name: &str, value: Value, global: bool) {
        if global || self.scopes.is_empty() {
            self.module
                .borrow_mut()
                .vars
                .insert(name.to_string(), value);
        } else {
            self.scopes
                .last_mut()
                .unwrap()
                .insert(name.to_string(), value);
        }
    }

    fn child_scope(&self) -> Self {
        let mut env = self.clone();
        env.scopes.push(HashMap::new());
        env
    }
}

struct Content {
    stmts: Vec<Stmt>,
    env: Env,
    outer: Option<Rc<Content>>,
}

#[derive(Clone, Default)]
struct Ctx {
    selectors: Option<Vec<String>>,
    content: Option<Rc<Content>>,
}

struct Extend {
    extenders: Vec<String>,
    target: String,
    optional: bool,
    line: usize,
    column: usize,
}

/// Deepest allowed chain of nested mixin and function calls. Runaway
/// recursion becomes an error instead of overflowing the stack.
const MAX_CALL_DEPTH: usize = 64;

type EvaluatedArgs = (Vec<Value>, Vec<(String, Value)>);

pub struct CompilerState {
    sources: HashMap<String, String>,
    modules: HashMap<String, Rc<RefCell<Module>>>,
    import_stack: Vec<String>,
    extends: Vec<Extend>,
    pub warnings: Vec<String>,
    call_depth: usize,
}

impl CompilerState {
    pub fn new(sources: HashMap<String, String>) -> Self {
        Self {
            sources: sources
                .into_iter()
                .map(|(path, css)| (normalize_path(&path), css))
                .collect(),
            modules: HashMap::new(),
            import_stack: Vec::new(),
            extends: Vec::new(),
            warnings: Vec::new(),
            call_depth: 0,
        }
    }

    pub fn compile(&mut self, scss: &str, entry: &str) -> Result<Vec<CssNode>, Error> {
        let stmts = parse(scss)?;
        let mut env = Env::root(entry);
        self.import_stack.push(normalize_path(entry));
        let nodes = self.eval_block(&stmts, &mut env, &Ctx::default());
        self.import_stack.pop();
        let mut nodes = nodes?;
        self.apply_extends(&mut nodes)?;
        Ok(merge_media(nodes))
    }

    fn eval_block(
        &mut self,
        stmts: &[Stmt],
        env: &mut Env,
        ctx: &Ctx,
    ) -> Result<Vec<CssNode>, Error> {
        let mut out = Vec::new();
        let mut pending: Vec<(String, String, bool)> = Vec::new();
        let flush = |pending: &mut Vec<(String, String, bool)>, out: &mut Vec<CssNode>| {
            if pending.is_empty() {
                return;
            }
            match &ctx.selectors {
                Some(selectors) => out.push(CssNode::Rule {
                    selectors: selectors.clone(),
                    declarations: std::mem::take(pending),
                }),
                None => {
                    for (prop, value, important) in pending.drain(..) {
                        out.push(CssNode::Declaration(prop, value, important));
                    }
                }
            }
        };

        for stmt in stmts {
            match stmt {
                Stmt::Declaration {
                    prop,
                    value,
                    important,
                    line,
                    column,
                } => {
                    let value = self
                        .eval_expr(value, env)
                        .map_err(|e| e.at(*line, *column))?;
                    if value == Value::Null {
                        continue;
                    }
                    pending.push((self.render_template(prop, env)?, value.to_css(), *important));
                }
                Stmt::Comment(text) => {
                    flush(&mut pending, &mut out);
                    out.push(CssNode::Comment(text.clone()));
                }
                Stmt::VarDecl {
                    name,
                    value,
                    default,
                    global,
                    line,
                    column,
                } => {
                    let configured = env.module.borrow().configured.contains(name);
                    if configured && !default && env.scopes.is_empty() {
                        return Err(Error::new(
                            format!(
                                "${name} was configured with @use but is not declared with !default"
                            ),
                            *line,
                            *column,
                        ));
                    }
                    if *default && env.lookup(name).is_some() {
                        continue;
                    }
                    let value = self
                        .eval_expr(value, env)
                        .map_err(|e| e.at(*line, *column))?;
                    env.set(name, value, *global);
                }
                Stmt::MixinDef { name, params, body } => {
                    env.module.borrow_mut().mixins.insert(
                        name.clone(),
                        Callable {
                            params: params.clone(),
                            body: body.clone(),
                            home: env.module.clone(),
                        },
                    );
                }
                Stmt::FunctionDef { name, params, body } => {
                    env.module.borrow_mut().functions.insert(
                        name.clone(),
                        Callable {
                            params: params.clone(),
                            body: body.clone(),
                            home: env.module.clone(),
                        },
                    );
                }
                Stmt::Rule {
                    selector,
                    body,
                    line,
                    column,
                } => {
                    flush(&mut pending, &mut out);
                    let rendered = self
                        .render_template(selector, env)
                        .map_err(|e| e.at(*line, *column))?;
                    let own = selector_list(&rendered);
                    let combined = match &ctx.selectors {
                        None => own,
                        Some(parents) => combine_selectors(parents, &own),
                    };
                    let mut child_env = env.child_scope();
                    let child_ctx = Ctx {
                        selectors: Some(combined),
                        content: ctx.content.clone(),
                    };
                    out.extend(self.eval_block(body, &mut child_env, &child_ctx)?);
                }
                Stmt::Include {
                    namespace,
                    name,
                    args,
                    kwargs,
                    content,
                    line,
                    column,
                } => {
                    let nodes = self
                        .eval_include(
                            namespace.as_deref(),
                            name,
                            args,
                            kwargs,
                            content.clone(),
                            env,
                            ctx,
                        )
                        .map_err(|e| e.at(*line, *column))?;
                    Self::absorb(nodes, &mut pending, &mut out, ctx);
                }
                Stmt::Content => {
                    if let Some(content) = &ctx.content {
                        let mut content_env = content.env.clone();
                        let content_ctx = Ctx {
                            selectors: ctx.selectors.clone(),
                            content: content.outer.clone(),
                        };
                        let nodes =
                            self.eval_block(&content.stmts, &mut content_env, &content_ctx)?;
                        Self::absorb(nodes, &mut pending, &mut out, ctx);
                    }
                }
                Stmt::If { branches } => {
                    for (condition, body) in branches {
                        let take = match condition {
                            None => true,
                            Some(expr) => self.eval_expr(expr, env)?.is_truthy(),
                        };
                        if take {
                            let mut child_env = env.child_scope();
                            let nodes = self.eval_block(body, &mut child_env, ctx)?;
                            Self::absorb(nodes, &mut pending, &mut out, ctx);
                            break;
                        }
                    }
                }
                Stmt::For {
                    var,
                    from,
                    to,
                    inclusive,
                    body,
                } => {
                    let from = self.eval_int(from, env)?;
                    let to = self.eval_int(to, env)?;
                    let step = if from <= to { 1 } else { -1 };
                    let mut i = from;
                    loop {
                        if (step > 0 && (i > to || (!inclusive && i == to)))
                            || (step < 0 && (i < to || (!inclusive && i == to)))
                        {
                            break;
                        }
                        let mut child_env = env.child_scope();
                        child_env.set(var, Value::number(i as f64), false);
                        let nodes = self.eval_block(body, &mut child_env, ctx)?;
                        Self::absorb(nodes, &mut pending, &mut out, ctx);
                        i += step;
                        if (i - from).abs() > 100_000 {
                            return Err(Error::message("@for loop too large"));
                        }
                    }
                }
                Stmt::Each { vars, list, body } => {
                    let list = self.eval_expr(list, env)?;
                    let items: Vec<Vec<Value>> = match &list {
                        Value::Map(pairs) => pairs
                            .iter()
                            .map(|(k, v)| vec![k.clone(), v.clone()])
                            .collect(),
                        _ => list
                            .as_list()
                            .into_iter()
                            .map(|item| {
                                if vars.len() > 1 {
                                    item.as_list()
                                } else {
                                    vec![item]
                                }
                            })
                            .collect(),
                    };
                    for item in items {
                        let mut child_env = env.child_scope();
                        for (index, var) in vars.iter().enumerate() {
                            child_env.set(
                                var,
                                item.get(index).cloned().unwrap_or(Value::Null),
                                false,
                            );
                        }
                        let nodes = self.eval_block(body, &mut child_env, ctx)?;
                        Self::absorb(nodes, &mut pending, &mut out, ctx);
                    }
                }
                Stmt::While { condition, body } => {
                    let mut iterations = 0;
                    while self.eval_expr(condition, env)?.is_truthy() {
                        let mut child_env = env.child_scope();
                        let nodes = self.eval_block(body, &mut child_env, ctx)?;
                        Self::absorb(nodes, &mut pending, &mut out, ctx);
                        iterations += 1;
                        if iterations > 100_000 {
                            return Err(Error::message("@while loop too large"));
                        }
                    }
                }
                Stmt::Import {
                    params,
                    line,
                    column,
                } => {
                    let nodes = self
                        .eval_import(params, env, ctx)
                        .map_err(|e| e.at(*line, *column))?;
                    Self::absorb(nodes, &mut pending, &mut out, ctx);
                }
                Stmt::Use {
                    path,
                    namespace,
                    star,
                    config,
                    line,
                    column,
                } => {
                    let nodes = self
                        .eval_use(path, namespace.as_deref(), *star, config, env)
                        .map_err(|e| e.at(*line, *column))?;
                    Self::absorb(nodes, &mut pending, &mut out, ctx);
                }
                Stmt::Extend {
                    selector,
                    optional,
                    line,
                    column,
                } => {
                    let Some(selectors) = &ctx.selectors else {
                        return Err(Error::new("@extend outside a rule", *line, *column));
                    };
                    let target = self.render_template(selector, env)?.trim().to_string();
                    self.extends.push(Extend {
                        extenders: selectors.clone(),
                        target,
                        optional: *optional,
                        line: *line,
                        column: *column,
                    });
                }
                Stmt::AtRule {
                    name,
                    params,
                    body,
                    line,
                    column,
                } => {
                    flush(&mut pending, &mut out);
                    out.extend(
                        self.eval_at_rule(name, params, body.as_deref(), env, ctx)
                            .map_err(|e| e.at(*line, *column))?,
                    );
                }
                Stmt::Debug(expr) => {
                    let value = self.eval_expr(expr, env)?;
                    self.warnings.push(format!("DEBUG: {}", value.to_css()));
                }
                Stmt::Warn(expr) => {
                    let value = self.eval_expr(expr, env)?;
                    self.warnings
                        .push(format!("WARNING: {}", value.to_interpolation()));
                }
                Stmt::Error(expr) => {
                    let value = self.eval_expr(expr, env)?;
                    return Err(Error::message(value.to_interpolation()));
                }
                Stmt::Return(_) => {
                    return Err(Error::message("@return outside a function"));
                }
            }
        }
        flush(&mut pending, &mut out);
        Ok(out)
    }

    fn absorb(
        nodes: Vec<CssNode>,
        pending: &mut Vec<(String, String, bool)>,
        out: &mut Vec<CssNode>,
        ctx: &Ctx,
    ) {
        for node in nodes {
            match node {
                CssNode::Rule {
                    selectors,
                    declarations,
                } if ctx.selectors.as_ref() == Some(&selectors) => {
                    pending.extend(declarations);
                }
                other => {
                    if !pending.is_empty() {
                        match &ctx.selectors {
                            Some(selectors) => out.push(CssNode::Rule {
                                selectors: selectors.clone(),
                                declarations: std::mem::take(pending),
                            }),
                            None => {
                                for (prop, value, important) in pending.drain(..) {
                                    out.push(CssNode::Declaration(prop, value, important));
                                }
                            }
                        }
                    }
                    out.push(other);
                }
            }
        }
    }

    fn eval_at_rule(
        &mut self,
        name: &str,
        params: &Template,
        body: Option<&[Stmt]>,
        env: &mut Env,
        ctx: &Ctx,
    ) -> Result<Vec<CssNode>, Error> {
        let params = normalize_space(&self.render_template(params, env)?);
        let Some(body) = body else {
            return Ok(vec![CssNode::Statement(format!("@{name} {params};"))]);
        };
        const BUBBLING: [&str; 5] = ["media", "supports", "layer", "container", "scope"];
        if BUBBLING.contains(&name) {
            let mut child_env = env.child_scope();
            let inner = self.eval_block(body, &mut child_env, ctx)?;
            if inner.is_empty() {
                return Ok(Vec::new());
            }
            return Ok(vec![CssNode::AtRule {
                name: name.to_string(),
                params,
                children: inner,
            }]);
        }
        // @keyframes, @font-face, @page and unknown at-rules: evaluate the
        // body without the enclosing selector.
        let mut child_env = env.child_scope();
        let inner_ctx = Ctx {
            selectors: None,
            content: ctx.content.clone(),
        };
        let inner = self.eval_block(body, &mut child_env, &inner_ctx)?;
        // An unknown at-rule inside a rule whose body is declarations
        // applies to the parent selector.
        let inner = if let Some(selectors) = &ctx.selectors {
            let (decls, rest): (Vec<_>, Vec<_>) = inner
                .into_iter()
                .partition(|node| matches!(node, CssNode::Declaration(..)));
            if decls.is_empty() {
                rest
            } else {
                let mut wrapped = vec![CssNode::Rule {
                    selectors: selectors.clone(),
                    declarations: decls
                        .into_iter()
                        .map(|node| match node {
                            CssNode::Declaration(p, v, i) => (p, v, i),
                            _ => unreachable!(),
                        })
                        .collect(),
                }];
                wrapped.extend(rest);
                wrapped
            }
        } else {
            inner
        };
        if inner.is_empty() {
            return Ok(Vec::new());
        }
        Ok(vec![CssNode::AtRule {
            name: name.to_string(),
            params,
            children: inner,
        }])
    }

    #[allow(clippy::too_many_arguments)]
    fn eval_include(
        &mut self,
        namespace: Option<&str>,
        name: &str,
        args: &[Expr],
        kwargs: &[(String, Expr)],
        content: Option<Vec<Stmt>>,
        env: &mut Env,
        ctx: &Ctx,
    ) -> Result<Vec<CssNode>, Error> {
        let module = self.resolve_module(namespace, env)?;
        let callable = module
            .borrow()
            .mixins
            .get(name)
            .cloned()
            .ok_or_else(|| Error::message(format!("undefined mixin {name}")))?;
        let (args, kwargs) = self.eval_args(args, kwargs, env)?;
        let mut callee_env = Env {
            module: callable.home.clone(),
            scopes: vec![HashMap::new()],
            source: env.source.clone(),
        };
        self.bind_params(&callable.params, args, kwargs, &mut callee_env, name)?;
        let content = content.map(|stmts| {
            Rc::new(Content {
                stmts,
                env: env.clone(),
                outer: ctx.content.clone(),
            })
        });
        let callee_ctx = Ctx {
            selectors: ctx.selectors.clone(),
            content,
        };
        self.enter_call(name)?;
        let nodes = self.eval_block(&callable.body, &mut callee_env, &callee_ctx);
        self.call_depth -= 1;
        nodes
    }

    fn enter_call(&mut self, name: &str) -> Result<(), Error> {
        if self.call_depth >= MAX_CALL_DEPTH {
            return Err(Error::message(format!(
                "recursion too deep while calling {name}"
            )));
        }
        self.call_depth += 1;
        Ok(())
    }

    fn resolve_module(
        &self,
        namespace: Option<&str>,
        env: &Env,
    ) -> Result<Rc<RefCell<Module>>, Error> {
        match namespace {
            None => Ok(env.module.clone()),
            Some(ns) => env
                .module
                .borrow()
                .namespaces
                .get(ns)
                .cloned()
                .ok_or_else(|| Error::message(format!("no module with namespace {ns}"))),
        }
    }

    fn eval_args(
        &mut self,
        args: &[Expr],
        kwargs: &[(String, Expr)],
        env: &mut Env,
    ) -> Result<EvaluatedArgs, Error> {
        let mut values = Vec::new();
        for arg in args {
            if let Expr::Unary(op, inner) = arg {
                if op == "..." {
                    values.extend(self.eval_expr(inner, env)?.as_list());
                    continue;
                }
            }
            values.push(self.eval_expr(arg, env)?);
        }
        let mut kw_values = Vec::new();
        for (name, expr) in kwargs {
            kw_values.push((name.clone(), self.eval_expr(expr, env)?));
        }
        Ok((values, kw_values))
    }

    fn bind_params(
        &mut self,
        params: &[Param],
        args: Vec<Value>,
        kwargs: Vec<(String, Value)>,
        env: &mut Env,
        name: &str,
    ) -> Result<(), Error> {
        let mut args = args.into_iter();
        for param in params {
            if param.rest {
                let rest: Vec<Value> = args.by_ref().collect();
                env.set(&param.name, Value::List(rest, Separator::Comma), false);
                continue;
            }
            let value = match args.next() {
                Some(value) => value,
                None => match kwargs.iter().find(|(kw, _)| kw == &param.name) {
                    Some((_, value)) => value.clone(),
                    None => match &param.default {
                        Some(default) => self.eval_expr(default, env)?,
                        None => {
                            return Err(Error::message(format!(
                                "missing argument ${} for {name}",
                                param.name
                            )));
                        }
                    },
                },
            };
            env.set(&param.name, value, false);
        }
        if args.next().is_some() {
            return Err(Error::message(format!("too many arguments for {name}")));
        }
        for (kw, _) in &kwargs {
            if !params.iter().any(|p| &p.name == kw) {
                return Err(Error::message(format!(
                    "no argument named ${kw} for {name}"
                )));
            }
        }
        Ok(())
    }

    fn eval_int(&mut self, expr: &Expr, env: &mut Env) -> Result<i64, Error> {
        match self.eval_expr(expr, env)?.as_number() {
            Some((n, _)) => Ok(n.round() as i64),
            None => Err(Error::message("expected a number")),
        }
    }
}

impl CompilerState {
    fn eval_expr(&mut self, expr: &Expr, env: &mut Env) -> Result<Value, Error> {
        match expr {
            Expr::Number(value, unit) => Ok(Value::Number(*value, unit.clone())),
            Expr::Str(parts, quoted) => {
                let mut text = String::new();
                for part in parts {
                    match part {
                        TemplatePart::Text(t) => text.push_str(t),
                        TemplatePart::Expr(e) => {
                            text.push_str(&self.eval_expr(e, env)?.to_interpolation())
                        }
                    }
                }
                Ok(Value::Str(text, *quoted))
            }
            Expr::Color(color) => Ok(Value::Color(*color)),
            Expr::Bool(value) => Ok(Value::Bool(*value)),
            Expr::Null => Ok(Value::Null),
            Expr::Var { namespace, name } => {
                let value = match namespace {
                    None => env.lookup(name),
                    Some(ns) => self
                        .resolve_module(Some(ns), env)?
                        .borrow()
                        .vars
                        .get(name)
                        .cloned(),
                };
                value.ok_or_else(|| Error::message(format!("undefined variable ${name}")))
            }
            Expr::List(items, separator) => {
                let mut values = Vec::new();
                for item in items {
                    values.push(self.eval_expr(item, env)?);
                }
                Ok(Value::List(values, *separator))
            }
            Expr::Map(pairs) => {
                let mut values = Vec::new();
                for (key, value) in pairs {
                    values.push((self.eval_expr(key, env)?, self.eval_expr(value, env)?));
                }
                Ok(Value::Map(values))
            }
            Expr::Binary(left, op, right) => {
                if op == "and" {
                    let left = self.eval_expr(left, env)?;
                    return if left.is_truthy() {
                        self.eval_expr(right, env)
                    } else {
                        Ok(left)
                    };
                }
                if op == "or" {
                    let left = self.eval_expr(left, env)?;
                    return if left.is_truthy() {
                        Ok(left)
                    } else {
                        self.eval_expr(right, env)
                    };
                }
                let left = self.eval_expr(left, env)?;
                let right = self.eval_expr(right, env)?;
                binary_op(op, &left, &right)
            }
            Expr::Unary(op, inner) => {
                let value = self.eval_expr(inner, env)?;
                match op.as_str() {
                    "-" => match value.as_number() {
                        Some((n, unit)) => Ok(Value::Number(-n, unit.to_string())),
                        None => Ok(Value::ident(format!("-{}", value.to_css()))),
                    },
                    "not" => Ok(Value::Bool(!value.is_truthy())),
                    _ => Err(Error::message(format!("unknown unary operator {op}"))),
                }
            }
            Expr::Paren(inner) => self.eval_expr(inner, env),
            Expr::Interpolation(inner) => {
                Ok(Value::ident(self.eval_expr(inner, env)?.to_interpolation()))
            }
            Expr::RawCall { name, body } => {
                let rendered = self.render_template(body, env)?;
                Ok(Value::ident(format!("{name}({})", rendered.trim())))
            }
            Expr::Call {
                namespace,
                name,
                args,
                kwargs,
            } => self.eval_call(namespace.as_deref(), name, args, kwargs, env),
        }
    }

    fn eval_call(
        &mut self,
        namespace: Option<&str>,
        name: &str,
        args: &[Expr],
        kwargs: &[(String, Expr)],
        env: &mut Env,
    ) -> Result<Value, Error> {
        let module = self.resolve_module(namespace, env)?;
        let function = module.borrow().functions.get(name).cloned();
        if let Some(callable) = function {
            let (args, kwargs) = self.eval_args(args, kwargs, env)?;
            let mut callee_env = Env {
                module: callable.home.clone(),
                scopes: vec![HashMap::new()],
                source: env.source.clone(),
            };
            self.bind_params(&callable.params, args, kwargs, &mut callee_env, name)?;
            self.enter_call(name)?;
            let result = self.eval_function_body(&callable.body, &mut callee_env);
            self.call_depth -= 1;
            return result?
                .ok_or_else(|| Error::message(format!("function {name} did not @return")));
        }
        if namespace.is_some() {
            return Err(Error::message(format!("undefined function {name}")));
        }
        let (args, kwargs) = self.eval_args(args, kwargs, env)?;
        if kwargs.is_empty() {
            if let Some(result) = call_builtin(name, &args) {
                return result;
            }
        }
        // Plain CSS function: pass through with evaluated arguments.
        let mut rendered: Vec<String> = args.iter().map(Value::to_css).collect();
        for (kw, value) in &kwargs {
            rendered.push(format!("${kw}: {}", value.to_css()));
        }
        Ok(Value::ident(format!("{name}({})", rendered.join(", "))))
    }

    fn eval_function_body(
        &mut self,
        stmts: &[Stmt],
        env: &mut Env,
    ) -> Result<Option<Value>, Error> {
        for stmt in stmts {
            match stmt {
                Stmt::Return(expr) => return Ok(Some(self.eval_expr(expr, env)?)),
                Stmt::VarDecl {
                    name,
                    value,
                    default,
                    global,
                    ..
                } => {
                    if *default && env.lookup(name).is_some() {
                        continue;
                    }
                    let value = self.eval_expr(value, env)?;
                    env.set(name, value, *global);
                }
                Stmt::If { branches } => {
                    for (condition, body) in branches {
                        let take = match condition {
                            None => true,
                            Some(expr) => self.eval_expr(expr, env)?.is_truthy(),
                        };
                        if take {
                            let mut child = env.child_scope();
                            if let Some(value) = self.eval_function_body(body, &mut child)? {
                                return Ok(Some(value));
                            }
                            break;
                        }
                    }
                }
                Stmt::For {
                    var,
                    from,
                    to,
                    inclusive,
                    body,
                } => {
                    let from = self.eval_int(from, env)?;
                    let to = self.eval_int(to, env)?;
                    let step = if from <= to { 1 } else { -1 };
                    let mut i = from;
                    loop {
                        if (step > 0 && (i > to || (!inclusive && i == to)))
                            || (step < 0 && (i < to || (!inclusive && i == to)))
                        {
                            break;
                        }
                        let mut child = env.child_scope();
                        child.set(var, Value::number(i as f64), false);
                        if let Some(value) = self.eval_function_body(body, &mut child)? {
                            return Ok(Some(value));
                        }
                        i += step;
                    }
                }
                Stmt::Each { vars, list, body } => {
                    let list = self.eval_expr(list, env)?;
                    let items: Vec<Vec<Value>> = match &list {
                        Value::Map(pairs) => pairs
                            .iter()
                            .map(|(k, v)| vec![k.clone(), v.clone()])
                            .collect(),
                        _ => list
                            .as_list()
                            .into_iter()
                            .map(|item| {
                                if vars.len() > 1 {
                                    item.as_list()
                                } else {
                                    vec![item]
                                }
                            })
                            .collect(),
                    };
                    for item in items {
                        let mut child = env.child_scope();
                        for (index, var) in vars.iter().enumerate() {
                            child.set(var, item.get(index).cloned().unwrap_or(Value::Null), false);
                        }
                        if let Some(value) = self.eval_function_body(body, &mut child)? {
                            return Ok(Some(value));
                        }
                    }
                }
                Stmt::While { condition, body } => {
                    let mut iterations = 0;
                    while self.eval_expr(condition, env)?.is_truthy() {
                        let mut child = env.child_scope();
                        if let Some(value) = self.eval_function_body(body, &mut child)? {
                            return Ok(Some(value));
                        }
                        iterations += 1;
                        if iterations > 100_000 {
                            return Err(Error::message("@while loop too large"));
                        }
                    }
                }
                Stmt::Debug(expr) => {
                    let value = self.eval_expr(expr, env)?;
                    self.warnings.push(format!("DEBUG: {}", value.to_css()));
                }
                Stmt::Warn(expr) => {
                    let value = self.eval_expr(expr, env)?;
                    self.warnings
                        .push(format!("WARNING: {}", value.to_interpolation()));
                }
                Stmt::Error(expr) => {
                    let value = self.eval_expr(expr, env)?;
                    return Err(Error::message(value.to_interpolation()));
                }
                Stmt::MixinDef { name, params, body } => {
                    env.module.borrow_mut().mixins.insert(
                        name.clone(),
                        Callable {
                            params: params.clone(),
                            body: body.clone(),
                            home: env.module.clone(),
                        },
                    );
                }
                Stmt::FunctionDef { name, params, body } => {
                    env.module.borrow_mut().functions.insert(
                        name.clone(),
                        Callable {
                            params: params.clone(),
                            body: body.clone(),
                            home: env.module.clone(),
                        },
                    );
                }
                _ => {
                    return Err(Error::message(
                        "only variables, control flow and @return are allowed in @function",
                    ));
                }
            }
        }
        Ok(None)
    }

    fn render_template(&mut self, template: &Template, env: &mut Env) -> Result<String, Error> {
        let mut out = String::new();
        for part in &template.0 {
            match part {
                TemplatePart::Text(text) => out.push_str(&self.substitute_vars(text, env)),
                TemplatePart::Expr(expr) => {
                    out.push_str(&self.eval_expr(expr, env)?.to_interpolation())
                }
            }
        }
        Ok(out)
    }

    /// Bare `$var` substitution in at-rule params, e.g.
    /// `@media (min-width: $breakpoint)`.
    fn substitute_vars(&self, text: &str, env: &Env) -> String {
        let mut out = String::with_capacity(text.len());
        let bytes = text.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'$' {
                let end = crate::expr::ident_end(text, i + 1);
                if end > i + 1 {
                    if let Some(value) = env.lookup(&text[i + 1..end]) {
                        out.push_str(&value.to_interpolation());
                        i = end;
                        continue;
                    }
                }
            }
            let len = crate::expr::utf8_len(bytes[i]);
            out.push_str(&text[i..i + len]);
            i += len;
        }
        out
    }

    fn eval_import(
        &mut self,
        params: &str,
        env: &mut Env,
        ctx: &Ctx,
    ) -> Result<Vec<CssNode>, Error> {
        let Some((target, media)) = parse_import_params(params) else {
            return Ok(vec![CssNode::Statement(format!("@import {params};"))]);
        };
        let plain_css = target.starts_with("http://")
            || target.starts_with("https://")
            || target.starts_with("//")
            || target.ends_with(".css")
            || !media.is_empty();
        if plain_css {
            return Ok(vec![CssNode::Statement(format!("@import {params};"))]);
        }
        let resolved = self
            .resolve_source(&env.source, &target)
            .ok_or_else(|| Error::message(format!("@import not found: {target}")))?;
        if self.import_stack.contains(&resolved) {
            self.warnings
                .push(format!("circular @import of {resolved} skipped"));
            return Ok(Vec::new());
        }
        let source = self.sources[&resolved].clone();
        let stmts = parse(&source)?;
        let previous = env.source.clone();
        env.source = resolved.clone();
        self.import_stack.push(resolved);
        let nodes = self.eval_block(&stmts, env, ctx);
        self.import_stack.pop();
        env.source = previous;
        nodes
    }

    fn eval_use(
        &mut self,
        path: &str,
        namespace: Option<&str>,
        star: bool,
        config: &[(String, Expr)],
        env: &mut Env,
    ) -> Result<Vec<CssNode>, Error> {
        let resolved = self
            .resolve_source(&env.source, path)
            .ok_or_else(|| Error::message(format!("@use not found: {path}")))?;
        let (module, css) = if let Some(module) = self.modules.get(&resolved) {
            if !config.is_empty() {
                return Err(Error::message(format!(
                    "module {path} was already loaded and cannot be configured"
                )));
            }
            (module.clone(), Vec::new())
        } else {
            let module = Rc::new(RefCell::new(Module::default()));
            {
                let mut module_ref = module.borrow_mut();
                for (name, expr) in config {
                    let value = self.eval_expr(expr, env)?;
                    module_ref.vars.insert(name.clone(), value);
                    module_ref.configured.push(name.clone());
                }
            }
            self.modules.insert(resolved.clone(), module.clone());
            let source = self.sources[&resolved].clone();
            let stmts = parse(&source)?;
            let mut module_env = Env {
                module: module.clone(),
                scopes: Vec::new(),
                source: resolved.clone(),
            };
            self.import_stack.push(resolved.clone());
            let css = self.eval_block(&stmts, &mut module_env, &Ctx::default());
            self.import_stack.pop();
            (module, css?)
        };

        if star {
            let (vars, mixins, functions) = {
                let module_ref = module.borrow();
                (
                    module_ref.vars.clone(),
                    module_ref.mixins.clone(),
                    module_ref.functions.clone(),
                )
            };
            let mut target = env.module.borrow_mut();
            for (name, value) in vars {
                if !name.starts_with('-') && !name.starts_with('_') {
                    target.vars.entry(name).or_insert(value);
                }
            }
            for (name, callable) in mixins {
                if !name.starts_with('-') && !name.starts_with('_') {
                    target.mixins.entry(name).or_insert(callable);
                }
            }
            for (name, callable) in functions {
                if !name.starts_with('-') && !name.starts_with('_') {
                    target.functions.entry(name).or_insert(callable);
                }
            }
        } else {
            let namespace = namespace
                .map(str::to_string)
                .unwrap_or_else(|| default_namespace(path));
            env.module.borrow_mut().namespaces.insert(namespace, module);
        }
        Ok(css)
    }

    fn resolve_source(&self, base: &str, target: &str) -> Option<String> {
        let joined = if target.starts_with('/') {
            normalize_path(target)
        } else {
            match base.rfind('/') {
                Some(idx) => normalize_path(&format!("{}/{}", &base[..idx], target)),
                None => normalize_path(target),
            }
        };
        let (dir, file) = match joined.rfind('/') {
            Some(idx) => (&joined[..idx], &joined[idx + 1..]),
            None => ("", joined.as_str()),
        };
        let prefix = if dir.is_empty() {
            String::new()
        } else {
            format!("{dir}/")
        };
        let candidates = [
            joined.clone(),
            format!("{joined}.scss"),
            format!("{prefix}_{file}"),
            format!("{prefix}_{file}.scss"),
            format!("{joined}/_index.scss"),
            format!("{joined}/index.scss"),
        ];
        candidates
            .into_iter()
            .find(|candidate| self.sources.contains_key(candidate))
    }

    fn apply_extends(&mut self, nodes: &mut Vec<CssNode>) -> Result<(), Error> {
        // A few passes so placeholder-to-placeholder chains settle.
        for _ in 0..4 {
            let mut changed = false;
            for extend in &self.extends {
                changed |= extend_in_nodes(nodes, extend);
            }
            if !changed {
                break;
            }
        }
        for extend in &self.extends {
            if !extend.optional && !selector_exists(nodes, &extend.target) {
                // The target may have been a placeholder that got replaced;
                // that counts as found when an extender is present.
                let found = extend
                    .extenders
                    .iter()
                    .any(|extender| selector_exists(nodes, extender));
                if !found {
                    return Err(Error::new(
                        format!("@extend target {} was not found", extend.target),
                        extend.line,
                        extend.column,
                    ));
                }
            }
        }
        strip_placeholders(nodes);
        Ok(())
    }
}

fn extend_in_nodes(nodes: &mut [CssNode], extend: &Extend) -> bool {
    let mut changed = false;
    for node in nodes {
        match node {
            CssNode::Rule { selectors, .. } => {
                let mut additions = Vec::new();
                for selector in selectors.iter() {
                    if let Some(replaced) =
                        replace_target(selector, &extend.target, &extend.extenders)
                    {
                        for candidate in replaced {
                            if !selectors.contains(&candidate) && !additions.contains(&candidate) {
                                additions.push(candidate);
                            }
                        }
                    }
                }
                if !additions.is_empty() {
                    selectors.extend(additions);
                    changed = true;
                }
            }
            CssNode::AtRule { children, .. } => {
                changed |= extend_in_nodes(children, extend);
            }
            _ => {}
        }
    }
    changed
}

/// Replace `target` as a simple selector inside `selector` with each
/// extender. `.btn:hover` extended by `.link` gives `.link:hover`.
fn replace_target(selector: &str, target: &str, extenders: &[String]) -> Option<Vec<String>> {
    let mut results = Vec::new();
    let mut search_from = 0;
    while let Some(idx) = selector[search_from..].find(target) {
        let idx = search_from + idx;
        let before_ok = idx == 0
            || matches!(
                selector.as_bytes()[idx - 1],
                b' ' | b'>' | b'+' | b'~' | b',' | b'('
            );
        let after = idx + target.len();
        let after_ok = after == selector.len()
            || matches!(
                selector.as_bytes()[after],
                b' ' | b'>' | b'+' | b'~' | b',' | b':' | b'.' | b'#' | b'[' | b')'
            );
        if before_ok && after_ok {
            for extender in extenders {
                results.push(format!(
                    "{}{}{}",
                    &selector[..idx],
                    extender,
                    &selector[after..]
                ));
            }
            return Some(results);
        }
        search_from = idx + 1;
    }
    None
}

fn selector_exists(nodes: &[CssNode], target: &str) -> bool {
    nodes.iter().any(|node| match node {
        CssNode::Rule { selectors, .. } => selectors
            .iter()
            .any(|s| s == target || replace_target(s, target, &[target.to_string()]).is_some()),
        CssNode::AtRule { children, .. } => selector_exists(children, target),
        _ => false,
    })
}

fn strip_placeholders(nodes: &mut Vec<CssNode>) {
    nodes.retain_mut(|node| match node {
        CssNode::Rule { selectors, .. } => {
            selectors.retain(|s| !s.contains('%'));
            !selectors.is_empty()
        }
        CssNode::AtRule { children, .. } => {
            strip_placeholders(children);
            !children.is_empty()
        }
        _ => true,
    });
}

/// Merge nested `@media` into one query with `and`.
fn merge_media(nodes: Vec<CssNode>) -> Vec<CssNode> {
    let mut out = Vec::new();
    for node in nodes {
        match node {
            CssNode::AtRule {
                name,
                params,
                children,
            } => {
                let children = merge_media(children);
                if name == "media" {
                    let mut merged = Vec::new();
                    let mut rest = Vec::new();
                    for child in children {
                        match child {
                            CssNode::AtRule {
                                name: child_name,
                                params: child_params,
                                children: grandchildren,
                            } if child_name == "media" => {
                                merged.push(CssNode::AtRule {
                                    name: "media".into(),
                                    params: format!("{params} and {child_params}"),
                                    children: grandchildren,
                                });
                            }
                            other => rest.push(other),
                        }
                    }
                    if !rest.is_empty() {
                        out.push(CssNode::AtRule {
                            name,
                            params,
                            children: rest,
                        });
                    }
                    out.extend(merged);
                } else {
                    out.push(CssNode::AtRule {
                        name,
                        params,
                        children,
                    });
                }
            }
            other => out.push(other),
        }
    }
    out
}

fn selector_list(selector: &str) -> Vec<String> {
    split_top_level(selector, ',')
        .into_iter()
        .map(|s| normalize_space(s.trim()))
        .filter(|s| !s.is_empty())
        .collect()
}

fn combine_selectors(parents: &[String], children: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for parent in parents {
        for child in children {
            if child.contains('&') {
                out.push(child.replace('&', parent));
            } else if child.starts_with(':') || child.starts_with('[') {
                out.push(format!("{parent}{child}"));
            } else {
                out.push(format!("{parent} {child}"));
            }
        }
    }
    out
}

pub(crate) fn normalize_space(input: &str) -> String {
    input.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn parse_import_params(params: &str) -> Option<(String, String)> {
    let params = params.trim();
    if let Some(rest) = params.strip_prefix("url(") {
        let close = rest.find(')')?;
        return Some((
            rest[..close]
                .trim()
                .trim_matches(|c| c == '"' || c == '\'')
                .to_string(),
            rest[close + 1..].trim().to_string(),
        ));
    }
    let quote = params.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let rest = &params[quote.len_utf8()..];
    let close = rest.find(quote)?;
    Some((
        rest[..close].to_string(),
        rest[close + quote.len_utf8()..].trim().to_string(),
    ))
}

fn default_namespace(path: &str) -> String {
    let base = path.rsplit('/').next().unwrap_or(path);
    base.trim_start_matches('_')
        .strip_suffix(".scss")
        .unwrap_or(base.trim_start_matches('_'))
        .to_string()
}

fn normalize_path(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    parts.join("/")
}
