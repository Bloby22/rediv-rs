//! A tiny, dependency-free element description ([`ElementSpec`]) plus
//! HTML escaping.
//!
//! Every component in this crate first builds an `ElementSpec` — tag,
//! classes, attributes and children as plain data. From there it can be
//! rendered to an HTML string on any target ([`ElementSpec::to_html`],
//! useful for server-side rendering, emails and tests) or, on wasm32,
//! converted into a Rediv runtime `Node` by the `web` module. One
//! description, two renderers, no drift between them.

use std::fmt;

/// Escape text content: `&`, `<` and `>` become entities, so user text
/// can never break out of its element.
pub fn escape_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Escape a double-quoted attribute value: like [`escape_text`], plus
/// both quote characters.
pub fn escape_attr(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

/// One child of an [`ElementSpec`]: literal text (escaped on render) or
/// a nested element. There is deliberately no raw-HTML child — markup
/// always goes through the spec, so escaping cannot be bypassed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Child {
    /// Text content, escaped when rendered to HTML.
    Text(String),
    /// A nested element.
    Element(Box<ElementSpec>),
}

/// A plain-data description of one HTML element.
///
/// ```
/// use rediv_ui::ElementSpec;
///
/// let spec = ElementSpec::new("button")
///     .class("btn btn-primary")
///     .attr("type", "button")
///     .bool_attr("disabled", true)
///     .text("Save <now>");
/// assert_eq!(
///     spec.to_html(),
///     r#"<button class="btn btn-primary" type="button" disabled>Save &lt;now&gt;</button>"#
/// );
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElementSpec {
    tag: String,
    classes: Vec<String>,
    // `None` value = boolean attribute (`disabled`, `checked`, …).
    attrs: Vec<(String, Option<String>)>,
    children: Vec<Child>,
}

/// HTML void elements: rendered without a closing tag, children ignored.
fn is_void(tag: &str) -> bool {
    matches!(
        tag,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

impl ElementSpec {
    /// An empty element with the given tag name.
    pub fn new(tag: impl Into<String>) -> Self {
        ElementSpec {
            tag: tag.into(),
            classes: Vec::new(),
            attrs: Vec::new(),
            children: Vec::new(),
        }
    }

    /// The tag name, e.g. `"button"`.
    pub fn tag(&self) -> &str {
        &self.tag
    }

    /// The classes, in insertion order, deduplicated.
    pub fn classes(&self) -> &[String] {
        &self.classes
    }

    /// The attributes in insertion order; a `None` value is a boolean
    /// attribute. The `class` attribute is not in here — see
    /// [`ElementSpec::classes`].
    pub fn attrs(&self) -> &[(String, Option<String>)] {
        &self.attrs
    }

    /// The children, in order.
    pub fn children(&self) -> &[Child] {
        &self.children
    }

    /// Add one or more whitespace-separated classes. Duplicates are
    /// ignored, so builders can layer classes without checking.
    pub fn class(mut self, classes: impl AsRef<str>) -> Self {
        for class in classes.as_ref().split_whitespace() {
            if !self.classes.iter().any(|existing| existing == class) {
                self.classes.push(class.to_string());
            }
        }
        self
    }

    /// Add `classes` only when `enabled` is true.
    pub fn class_if(self, enabled: bool, classes: impl AsRef<str>) -> Self {
        if enabled { self.class(classes) } else { self }
    }

    /// Whether `class` is present.
    pub fn has_class(&self, class: &str) -> bool {
        self.classes.iter().any(|existing| existing == class)
    }

    /// The `class` attribute value (empty when there are no classes).
    pub fn class_string(&self) -> String {
        self.classes.join(" ")
    }

    /// Set an attribute, replacing any earlier attribute of the same
    /// name in place (position is kept, so output stays deterministic).
    pub fn attr(mut self, name: impl Into<String>, value: impl ToString) -> Self {
        self.set_attr(name.into(), Some(value.to_string()));
        self
    }

    /// Set an attribute only when `enabled` is true.
    pub fn attr_if(self, enabled: bool, name: impl Into<String>, value: impl ToString) -> Self {
        if enabled {
            self.attr(name, value)
        } else {
            self
        }
    }

    /// Set a boolean attribute (`disabled`, `checked`, …) when
    /// `enabled` is true; leave it absent otherwise.
    pub fn bool_attr(mut self, name: impl Into<String>, enabled: bool) -> Self {
        if enabled {
            self.set_attr(name.into(), None);
        }
        self
    }

    fn set_attr(&mut self, name: String, value: Option<String>) {
        if let Some(slot) = self
            .attrs
            .iter_mut()
            .find(|(existing, _)| *existing == name)
        {
            slot.1 = value;
        } else {
            self.attrs.push((name, value));
        }
    }

    /// The value of attribute `name`: `Some(Some(value))` for a valued
    /// attribute, `Some(None)` for a boolean one, `None` when absent.
    pub fn attr_value(&self, name: &str) -> Option<Option<&str>> {
        self.attrs
            .iter()
            .find(|(existing, _)| existing == name)
            .map(|(_, value)| value.as_deref())
    }

    /// Whether attribute `name` is present (valued or boolean).
    pub fn has_attr(&self, name: &str) -> bool {
        self.attr_value(name).is_some()
    }

    /// Remove attribute `name` if present. Used by the wasm bridge to
    /// hand `value`/`checked` over to the runtime's binding helpers
    /// instead of rendering them twice.
    pub fn remove_attr(&mut self, name: &str) {
        self.attrs.retain(|(existing, _)| existing != name);
    }

    /// Append a text child (escaped on render).
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.children.push(Child::Text(text.into()));
        self
    }

    /// Append a nested element child.
    pub fn child(mut self, child: ElementSpec) -> Self {
        self.children.push(Child::Element(Box::new(child)));
        self
    }

    /// Append a nested element child only when `enabled` is true.
    pub fn child_if(self, enabled: bool, child: ElementSpec) -> Self {
        if enabled { self.child(child) } else { self }
    }

    /// Render to an HTML string with all text and attribute values
    /// escaped. Void elements (`input`, `img`, …) get no closing tag
    /// and their children, if any, are ignored.
    pub fn to_html(&self) -> String {
        let mut out = String::new();
        self.write_html(&mut out);
        out
    }

    fn write_html(&self, out: &mut String) {
        out.push('<');
        out.push_str(&self.tag);
        if !self.classes.is_empty() {
            out.push_str(" class=\"");
            out.push_str(&escape_attr(&self.class_string()));
            out.push('"');
        }
        for (name, value) in &self.attrs {
            out.push(' ');
            out.push_str(name);
            if let Some(value) = value {
                out.push_str("=\"");
                out.push_str(&escape_attr(value));
                out.push('"');
            }
        }
        out.push('>');
        if is_void(&self.tag) {
            return;
        }
        for child in &self.children {
            match child {
                Child::Text(text) => out.push_str(&escape_text(text)),
                Child::Element(element) => element.write_html(out),
            }
        }
        out.push_str("</");
        out.push_str(&self.tag);
        out.push('>');
    }
}

impl fmt::Display for ElementSpec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_html())
    }
}
