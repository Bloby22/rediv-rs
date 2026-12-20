//! Printing evaluated CSS nodes, expanded or compressed.

use crate::eval::CssNode;

/// Output style, like Sass `--style`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Style {
    #[default]
    Expanded,
    Compressed,
}

pub fn print(nodes: &[CssNode], style: Style) -> String {
    let mut out = String::new();
    print_nodes(nodes, 0, &mut out);
    match style {
        Style::Expanded => out,
        Style::Compressed => {
            // Reuse the PostCSS minifier for compressed output.
            let processor =
                rediv_postcss::Processor::new().use_plugin(rediv_postcss::MinifyPlugin::new());
            match processor.process(&out) {
                Ok(output) => output.css,
                Err(_) => out,
            }
        }
    }
}

fn print_nodes(nodes: &[CssNode], indent: usize, out: &mut String) {
    for node in nodes {
        print_node(node, indent, out);
    }
}

fn pad(indent: usize, out: &mut String) {
    for _ in 0..indent {
        out.push_str("  ");
    }
}

fn print_node(node: &CssNode, indent: usize, out: &mut String) {
    match node {
        CssNode::Rule {
            selectors,
            declarations,
        } => {
            pad(indent, out);
            out.push_str(&selectors.join(", "));
            out.push_str(" {\n");
            for (prop, value, important) in declarations {
                pad(indent + 1, out);
                out.push_str(prop);
                out.push_str(": ");
                out.push_str(value);
                if *important {
                    out.push_str(" !important");
                }
                out.push_str(";\n");
            }
            pad(indent, out);
            out.push_str("}\n");
        }
        CssNode::AtRule {
            name,
            params,
            children,
        } => {
            pad(indent, out);
            out.push('@');
            out.push_str(name);
            if !params.is_empty() {
                out.push(' ');
                out.push_str(params);
            }
            out.push_str(" {\n");
            print_nodes(children, indent + 1, out);
            pad(indent, out);
            out.push_str("}\n");
        }
        CssNode::Declaration(prop, value, important) => {
            pad(indent, out);
            out.push_str(prop);
            out.push_str(": ");
            out.push_str(value);
            if *important {
                out.push_str(" !important");
            }
            out.push_str(";\n");
        }
        CssNode::Statement(statement) => {
            pad(indent, out);
            out.push_str(statement);
            out.push('\n');
        }
        CssNode::Comment(text) => {
            pad(indent, out);
            out.push_str("/*");
            out.push_str(text);
            out.push_str("*/\n");
        }
    }
}
