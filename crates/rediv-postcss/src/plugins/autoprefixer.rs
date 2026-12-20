//! Add vendor prefixes, like Autoprefixer — for the properties and values
//! that still need them in current browsers.
//!
//! This is a curated table, not a Can I Use database: `user-select`,
//! `appearance`, `backdrop-filter`, `mask`, `hyphens`,
//! `print-color-adjust`, `text-size-adjust`, `position: sticky`,
//! `width: fit-content`, `::placeholder` and `::selection`, among others.
//! Prefixes already present in a rule are never duplicated, and each
//! vendor can be switched off.

use crate::ast::{Declaration, Node, Stylesheet};
use crate::error::Error;
use crate::plugin::{Context, Plugin};
use crate::plugins::nesting::selector_list;

#[derive(Debug, Clone, Copy)]
pub struct AutoprefixerPlugin {
    webkit: bool,
    moz: bool,
    ms: bool,
}

impl Default for AutoprefixerPlugin {
    fn default() -> Self {
        Self {
            webkit: true,
            moz: true,
            ms: true,
        }
    }
}

impl AutoprefixerPlugin {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn webkit(mut self, enabled: bool) -> Self {
        self.webkit = enabled;
        self
    }

    pub fn moz(mut self, enabled: bool) -> Self {
        self.moz = enabled;
        self
    }

    pub fn ms(mut self, enabled: bool) -> Self {
        self.ms = enabled;
        self
    }

    fn enabled(&self, prefix: &str) -> bool {
        match prefix {
            "-webkit-" => self.webkit,
            "-moz-" => self.moz,
            "-ms-" => self.ms,
            _ => false,
        }
    }
}

/// (property, prefixes it needs)
const PROPERTY_PREFIXES: &[(&str, &[&str])] = &[
    ("user-select", &["-webkit-", "-moz-", "-ms-"]),
    ("appearance", &["-webkit-", "-moz-"]),
    ("backdrop-filter", &["-webkit-"]),
    ("mask", &["-webkit-"]),
    ("mask-image", &["-webkit-"]),
    ("mask-size", &["-webkit-"]),
    ("mask-position", &["-webkit-"]),
    ("mask-repeat", &["-webkit-"]),
    ("hyphens", &["-webkit-", "-ms-"]),
    ("print-color-adjust", &["-webkit-"]),
    ("text-size-adjust", &["-webkit-", "-ms-"]),
    ("tab-size", &["-moz-"]),
    ("text-decoration-skip-ink", &["-webkit-"]),
    ("font-kerning", &["-webkit-"]),
    ("clip-path", &["-webkit-"]),
    ("box-decoration-break", &["-webkit-"]),
    ("background-clip", &["-webkit-"]),
];

/// (property, value, prefixed value, prefix)
const VALUE_PREFIXES: &[(&str, &str, &str, &str)] = &[
    ("position", "sticky", "-webkit-sticky", "-webkit-"),
    ("width", "fit-content", "-moz-fit-content", "-moz-"),
    ("height", "fit-content", "-moz-fit-content", "-moz-"),
    ("min-width", "fit-content", "-moz-fit-content", "-moz-"),
    ("max-width", "fit-content", "-moz-fit-content", "-moz-"),
    ("cursor", "grab", "-webkit-grab", "-webkit-"),
    ("cursor", "grabbing", "-webkit-grabbing", "-webkit-"),
];

/// (pseudo-element, prefixed replacements)
const SELECTOR_PREFIXES: &[(&str, &[&str])] = &[
    (
        "::placeholder",
        &[
            "::-webkit-input-placeholder",
            "::-moz-placeholder",
            ":-ms-input-placeholder",
        ],
    ),
    ("::selection", &["::-moz-selection"]),
];

impl Plugin for AutoprefixerPlugin {
    fn name(&self) -> &str {
        "rediv-postcss-autoprefixer"
    }

    fn process(&self, sheet: &mut Stylesheet, _ctx: &mut Context) -> Result<(), Error> {
        sheet.nodes = self.process_nodes(std::mem::take(&mut sheet.nodes));
        Ok(())
    }
}

impl AutoprefixerPlugin {
    fn process_nodes(&self, nodes: Vec<Node>) -> Vec<Node> {
        let mut out = Vec::new();
        for node in nodes {
            match node {
                Node::Rule(mut rule) => {
                    rule.children = self.prefix_declarations(rule.children);
                    // Prefixed pseudo-element clones go before the original,
                    // like Autoprefixer emits them.
                    for clone in self.selector_clones(&rule) {
                        out.push(Node::Rule(clone));
                    }
                    out.push(Node::Rule(rule));
                }
                Node::AtRule(mut at) => {
                    if let Some(children) = at.children.take() {
                        at.children = Some(self.process_nodes(children));
                    }
                    out.push(Node::AtRule(at));
                }
                other => out.push(other),
            }
        }
        out
    }

    fn prefix_declarations(&self, children: Vec<Node>) -> Vec<Node> {
        let existing: Vec<String> = children
            .iter()
            .filter_map(|n| n.as_declaration().map(|d| d.prop.clone()))
            .collect();
        let mut out = Vec::new();
        for child in children {
            if let Node::Declaration(decl) = &child {
                for prefixed in self.prefixed_declarations(decl, &existing) {
                    out.push(Node::Declaration(prefixed));
                }
            }
            out.push(child);
        }
        out
    }

    fn prefixed_declarations(&self, decl: &Declaration, existing: &[String]) -> Vec<Declaration> {
        let mut out = Vec::new();
        for (prop, prefixes) in PROPERTY_PREFIXES {
            if decl.prop == *prop {
                for prefix in *prefixes {
                    let prefixed_prop = format!("{prefix}{prop}");
                    if self.enabled(prefix) && !existing.contains(&prefixed_prop) {
                        out.push(Declaration {
                            prop: prefixed_prop,
                            ..decl.clone()
                        });
                    }
                }
            }
        }
        for (prop, value, prefixed_value, prefix) in VALUE_PREFIXES {
            if decl.prop == *prop && decl.value.eq_ignore_ascii_case(value) && self.enabled(prefix)
            {
                out.push(Declaration {
                    value: prefixed_value.to_string(),
                    ..decl.clone()
                });
            }
        }
        out
    }

    fn selector_clones(&self, rule: &crate::ast::Rule) -> Vec<crate::ast::Rule> {
        let mut clones = Vec::new();
        for (pseudo, replacements) in SELECTOR_PREFIXES {
            if !rule.selector.contains(pseudo) {
                continue;
            }
            for replacement in *replacements {
                let prefix = if replacement.contains("-webkit-") {
                    "-webkit-"
                } else if replacement.contains("-moz-") {
                    "-moz-"
                } else {
                    "-ms-"
                };
                if !self.enabled(prefix) {
                    continue;
                }
                let selector = selector_list(&rule.selector)
                    .into_iter()
                    .filter(|s| s.contains(pseudo))
                    .map(|s| s.replace(pseudo, replacement))
                    .collect::<Vec<_>>()
                    .join(", ");
                if !selector.is_empty() {
                    clones.push(crate::ast::Rule {
                        selector,
                        ..rule.clone()
                    });
                }
            }
        }
        clones
    }
}
