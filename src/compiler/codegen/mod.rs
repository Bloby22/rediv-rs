//! Turning markup nodes into calls to the runtime builder API.

pub mod scoped;

use crate::compiler::ast::*;

const RT: &str = "::rediv::runtime";

/// The Rust expression for one node. It evaluates to a runtime `Node`,
/// except `{expr}`, which is whatever the expression is.
pub fn node(node: &Node) -> String {
    match node {
        Node::Element(element) => {
            let mut out = format!("{RT}::el({:?})", element.tag);
            for attr in &element.attrs {
                out.push_str(&attribute(attr));
            }
            for child in &element.children {
                out.push_str(&format!(".child({})", self::node(child)));
            }
            out + ".build()"
        }
        Node::Component(call) => component_call(call),
        Node::Text(text) => format!("{RT}::text({})", text.literal),
        Node::Expr(expr) => value(&expr.code),
        Node::Fragment(fragment) => list(&fragment.children),
        Node::If(node) => if_chain(node),
        Node::For(node) => {
            let body = one(&node.body);
            let body = match &node.key {
                Some(key) => {
                    format!("{RT}::keyed(::std::string::ToString::to_string(&({key})), {body})")
                }
                None => body,
            };
            format!(
                "{RT}::fragment(::std::iter::IntoIterator::into_iter({}).map(|{}| {body})\
                 .collect::<::std::vec::Vec<_>>())",
                node.iter, node.pat
            )
        }
        Node::Match(node) => {
            let arms: String = node
                .arms
                .iter()
                .map(|arm| {
                    let guard = arm
                        .guard
                        .as_ref()
                        .map(|guard| format!(" if {guard}"))
                        .unwrap_or_default();
                    format!("{}{guard} => {}, ", arm.pat, one(&arm.body))
                })
                .collect();
            format!("match {} {{ {arms}}}", node.scrutinee)
        }
        Node::Style(style) => format!("{RT}::style_node({:?})", style.css),
        Node::Script(script) if script.attrs.is_empty() => {
            format!("{RT}::script_node({:?})", script.code)
        }
        Node::Script(script) => {
            let mut out = format!("{RT}::el(\"script\")");
            for attr in &script.attrs {
                out.push_str(&attribute(attr));
            }
            if !script.code.is_empty() {
                out.push_str(&format!(".child({RT}::text({:?}))", script.code));
            }
            out + ".build()"
        }
    }
}

fn attribute(attr: &Attr) -> String {
    match attr {
        Attr::Spread { expr, .. } => format!(".spread({expr})"),
        Attr::Named { name, value, .. } => {
            let event = name.strip_prefix("on").filter(|rest| !rest.is_empty());
            match value {
                AttrValue::Expr(code) if name == "key" => {
                    format!(".key(::std::string::ToString::to_string(&({code})))")
                }
                AttrValue::Str(text) if name == "key" => format!(".key({text:?})"),
                AttrValue::Expr(code) if name == "ref" => format!(".node_ref({code})"),
                AttrValue::Expr(code) if event.is_some() => {
                    format!(".on({:?}, {code})", event.unwrap_or_default())
                }
                AttrValue::Expr(code) if is_boolean(name) => {
                    format!(".bool_attr({name:?}, {code})")
                }
                AttrValue::Expr(code) => format!(".attr({name:?}, {code})"),
                AttrValue::Str(text) => format!(".attr({name:?}, {text:?})"),
                AttrValue::None => format!(".bool_attr({name:?}, true)"),
            }
        }
    }
}

fn is_boolean(name: &str) -> bool {
    crate::compiler::analyze::html_rules::is_boolean_attr(name)
}

/// `<Name a={x} />` is `Name(NameProps { a: x })`; with neither attributes
/// nor children it is `Name()`.
fn component_call(call: &ComponentCall) -> String {
    if call.attrs.is_empty() && call.children.is_empty() {
        return format!("{}()", call.path);
    }
    let mut fields: Vec<String> = call
        .attrs
        .iter()
        .map(|attr| match attr {
            Attr::Spread { expr, .. } => format!("..{expr}"),
            Attr::Named { name, value, .. } => {
                let name = name.replace('-', "_");
                match value {
                    AttrValue::Expr(code) => format!("{name}: {code}"),
                    AttrValue::Str(text) => {
                        format!("{name}: ::std::convert::From::from({text:?})")
                    }
                    AttrValue::None => format!("{name}: true"),
                }
            }
        })
        .collect();
    if !call.children.is_empty() {
        let children: Vec<String> = call.children.iter().map(child).collect();
        fields.push(format!("children: ::std::vec![{}]", children.join(", ")));
    }
    // A struct update (`..props`) has to come last.
    fields.sort_by_key(|field| field.starts_with(".."));
    format!("{0}({0}Props {{ {1} }})", call.path, fields.join(", "))
}

/// `{expr}` from markup, in braces only when it needs them to be one
/// expression (statements, or a comment that would swallow what follows).
fn value(code: &str) -> String {
    if code.contains(';') || code.contains("//") {
        format!("{{ {code}\n }}")
    } else {
        code.to_string()
    }
}

/// A node as a `Node` value.
fn child(node: &Node) -> String {
    match node {
        Node::Expr(expr) => format!("{RT}::IntoNode::into_node({})", value(&expr.code)),
        other => self::node(other),
    }
}

/// Several siblings as one `Node`.
fn list(children: &[Node]) -> String {
    let children: Vec<String> = children.iter().map(child).collect();
    format!("{RT}::fragment(::std::vec![{}])", children.join(", "))
}

/// The body of a block: a single node stays itself.
fn one(children: &[Node]) -> String {
    match children {
        [] => format!("{RT}::Node::Empty"),
        [only] => child(only),
        many => list(many),
    }
}

fn if_chain(node: &IfNode) -> String {
    let otherwise = match &node.otherwise {
        Some(Else::If(next)) => if_chain(next),
        Some(Else::Block(children)) => format!("{{ {} }}", one(children)),
        None => format!("{{ {RT}::Node::Empty }}"),
    };
    format!(
        "if {} {{ {} }} else {otherwise}",
        node.cond,
        one(&node.then)
    )
}

/// A `#[component]` function. Parameters become a `NameProps` struct so that
/// markup can pass them by name, in any order.
pub fn component(component: &Component) -> String {
    let Component {
        vis,
        name,
        generics,
        params,
        ..
    } = component;
    let body: String = component
        .body
        .iter()
        .map(|part| match part {
            Part::Rust(chunk) => chunk.code.clone(),
            Part::Markup(nodes) => one(nodes),
        })
        .collect();
    let attrs: String = component.attrs.iter().map(|a| format!("{a}\n")).collect();
    let ret = component
        .ret
        .clone()
        .unwrap_or_else(|| format!("{RT}::Node"));
    let bounds = component
        .where_clause
        .as_ref()
        .map(|clause| format!(" {clause}"))
        .unwrap_or_default();
    let mut out = String::new();
    let mut signature = String::new();
    let mut unpack = String::new();
    if !params.is_empty() {
        let fields: String = params
            .iter()
            .map(|p| format!("    pub {}: {},\n", p.name, p.ty))
            .collect();
        out = format!("{vis} struct {name}Props{generics}{bounds} {{\n{fields}}}\n\n");
        let names: Vec<String> = params
            .iter()
            .map(|p| {
                let mutable = if p.mutable { "mut " } else { "" };
                format!("{mutable}{}", p.name)
            })
            .collect();
        signature = format!("props: {name}Props{}", generic_names(generics));
        unpack = format!("\n    let {name}Props {{ {} }} = props;", names.join(", "));
    }
    format!(
        "{out}{attrs}#[allow(non_snake_case)]\n{vis} fn {name}{generics}({signature}) -> {ret}{bounds} {{{unpack}{body}}}"
    )
}

/// `<T: Display, const N: usize>` to `<T, N>`.
fn generic_names(generics: &str) -> String {
    let Some(inner) = generics.strip_prefix('<').and_then(|g| g.strip_suffix('>')) else {
        return String::new();
    };
    let mut names = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    for (i, ch) in inner.char_indices().chain([(inner.len(), ',')]) {
        match ch {
            '<' | '(' | '[' => depth += 1,
            '>' if inner[..i].ends_with('-') => {}
            '>' | ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                let item = inner[start..i].trim();
                let item = item.strip_prefix("const ").unwrap_or(item);
                let name = item.split([':', '=']).next().unwrap_or_default().trim();
                if !name.is_empty() {
                    names.push(name);
                }
                start = i + 1;
            }
            _ => {}
        }
    }
    format!("<{}>", names.join(", "))
}
