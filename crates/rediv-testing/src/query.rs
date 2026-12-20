//! Finding elements in a virtual tree, in the Testing Library spirit:
//! prefer role + accessible name, then label text, then visible text;
//! `data-testid` is the escape hatch.
//!
//! Every query comes in three flavours on [`crate::Screen`] (and as
//! free functions taking a root `&VNode` here):
//!
//! - `get_by_*` — exactly one match, panics otherwise with the
//!   pretty-printed tree in the message;
//! - `query_by_*` — `Option`, panics on *multiple* matches;
//! - `get_all_by_*` — every match, possibly none.
//!
//! Matches are [`Element`] handles: a snapshot of the element plus its
//! path in the tree, which is how the harness fires events on the
//! current render even after re-renders. Re-query after a structural
//! change; a path that now points at a different tag is reported as
//! stale instead of silently clicking the wrong thing.

use std::fmt;

use crate::snapshot::{pretty, pretty_element};
use crate::vnode::{VElement, VNode, normalize_space};

/// How a text query matches. A plain `&str` means [`TextMatch::Exact`]
/// after whitespace normalization, like Testing Library's default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextMatch {
    /// Whole normalized text equals the pattern.
    Exact(String),
    /// Normalized text contains the pattern.
    Contains(String),
    /// Whole normalized text equals the pattern, ignoring case.
    ExactIgnoreCase(String),
    /// Normalized text contains the pattern, ignoring case.
    ContainsIgnoreCase(String),
}

impl TextMatch {
    /// Test a candidate string (normalized before comparison).
    pub fn matches(&self, candidate: &str) -> bool {
        let candidate = normalize_space(candidate);
        match self {
            Self::Exact(pattern) => candidate == normalize_space(pattern),
            Self::Contains(pattern) => candidate.contains(&normalize_space(pattern)),
            Self::ExactIgnoreCase(pattern) => {
                candidate.eq_ignore_ascii_case(&normalize_space(pattern))
            }
            Self::ContainsIgnoreCase(pattern) => candidate
                .to_ascii_lowercase()
                .contains(&normalize_space(pattern).to_ascii_lowercase()),
        }
    }

    fn describe(&self) -> String {
        match self {
            Self::Exact(pattern) => format!("exactly {pattern:?}"),
            Self::Contains(pattern) => format!("containing {pattern:?}"),
            Self::ExactIgnoreCase(pattern) => format!("exactly {pattern:?} (ignoring case)"),
            Self::ContainsIgnoreCase(pattern) => {
                format!("containing {pattern:?} (ignoring case)")
            }
        }
    }
}

impl From<&str> for TextMatch {
    fn from(pattern: &str) -> Self {
        Self::Exact(pattern.to_string())
    }
}

impl From<String> for TextMatch {
    fn from(pattern: String) -> Self {
        Self::Exact(pattern)
    }
}

/// Exact text match (after whitespace normalization).
pub fn exact(pattern: impl Into<String>) -> TextMatch {
    TextMatch::Exact(pattern.into())
}

/// Substring text match (after whitespace normalization).
pub fn contains(pattern: impl Into<String>) -> TextMatch {
    TextMatch::Contains(pattern.into())
}

/// Exact text match, ignoring case.
pub fn exact_ignore_case(pattern: impl Into<String>) -> TextMatch {
    TextMatch::ExactIgnoreCase(pattern.into())
}

/// Substring text match, ignoring case.
pub fn contains_ignore_case(pattern: impl Into<String>) -> TextMatch {
    TextMatch::ContainsIgnoreCase(pattern.into())
}

/// A found element: snapshot plus its path from the tree root.
///
/// The snapshot is what matchers read; the path is what the harness
/// uses to fire events on the live tree, so clicking the same handle
/// twice across re-renders works as long as the element stays in place.
#[derive(Clone)]
pub struct Element {
    element: VElement,
    path: Vec<usize>,
    hidden_in_tree: bool,
    role: Option<String>,
    accessible_name: Option<String>,
    label_text: Option<String>,
}

impl Element {
    /// The underlying virtual element snapshot.
    pub fn node(&self) -> &VElement {
        &self.element
    }

    /// Path of child indices from the root to this element.
    pub fn path(&self) -> &[usize] {
        &self.path
    }

    /// Tag name, e.g. `"button"`.
    pub fn tag(&self) -> &str {
        &self.element.tag
    }

    /// Attribute value, if present.
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.element.attr(name)
    }

    /// Whether the attribute is present.
    pub fn has_attr(&self, name: &str) -> bool {
        self.element.has_attr(name)
    }

    /// Whether the element carries the class.
    pub fn has_class(&self, class: &str) -> bool {
        self.element.has_class(class)
    }

    /// All class names.
    pub fn classes(&self) -> Vec<String> {
        self.element.all_classes()
    }

    /// Normalized text under the element.
    pub fn text_content(&self) -> String {
        self.element.text_content()
    }

    /// Form value (`value` attribute, or textarea text).
    pub fn value(&self) -> Option<String> {
        self.element.value()
    }

    /// Effective ARIA role: explicit `role` attribute wins, otherwise
    /// the implicit role of the tag. `None` for generic elements and
    /// `role="none"`/`"presentation"`.
    pub fn role(&self) -> Option<&str> {
        self.role.as_deref()
    }

    /// Accessible name as computed at query time (see
    /// [`accessible_name`] for the precedence rules).
    pub fn accessible_name(&self) -> Option<&str> {
        self.accessible_name.as_deref()
    }

    /// Text of the associated `<label>`, if any.
    pub fn label_text(&self) -> Option<&str> {
        self.label_text.as_deref()
    }

    /// Disabled via `disabled` or `aria-disabled="true"`.
    pub fn is_disabled(&self) -> bool {
        self.element.is_disabled()
    }

    /// Visible in the tree: neither the element nor any ancestor is
    /// hidden (`hidden`, `aria-hidden`, `display: none`,
    /// `visibility: hidden`, `input[type=hidden]`). This is a tree
    /// check, not layout — there is no layout engine here.
    pub fn is_visible(&self) -> bool {
        !self.hidden_in_tree
    }

    /// Pretty-printed form of this element alone.
    pub fn pretty(&self) -> String {
        pretty_element(&self.element)
    }
}

impl fmt::Debug for Element {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Element({:?} at {:?})", self.element.tag, self.path)
    }
}

impl fmt::Display for Element {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.pretty())
    }
}

/// The implicit ARIA role of an element, before any explicit `role`
/// attribute. Covers the common HTML elements; anything unlisted is
/// generic (`None`). This is an approximation of the ARIA-in-HTML
/// mapping, not the full spec (no scoped `header`/`footer` rules, no
/// `section` naming requirement beyond `aria-label`).
pub fn implicit_role(element: &VElement) -> Option<&'static str> {
    let role = match element.tag.as_str() {
        "button" => "button",
        "a" | "area" => {
            if element.has_attr("href") {
                "link"
            } else {
                return None;
            }
        }
        "input" => match element
            .attr("type")
            .unwrap_or("text")
            .to_ascii_lowercase()
            .as_str()
        {
            "button" | "submit" | "reset" | "image" => "button",
            "checkbox" => "checkbox",
            "radio" => "radio",
            "number" => "spinbutton",
            "range" => "slider",
            "search" => "searchbox",
            "hidden" => return None,
            _ => "textbox",
        },
        "textarea" => "textbox",
        "select" => {
            if element.has_attr("multiple") {
                "listbox"
            } else {
                "combobox"
            }
        }
        "option" => "option",
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => "heading",
        "img" => {
            if element.attr("alt") == Some("") {
                return None; // decorative
            }
            "img"
        }
        "nav" => "navigation",
        "main" => "main",
        "header" => "banner",
        "footer" => "contentinfo",
        "aside" => "complementary",
        "form" => "form",
        "article" => "article",
        "section" => {
            if element.has_attr("aria-label") || element.has_attr("aria-labelledby") {
                "region"
            } else {
                return None;
            }
        }
        "ul" | "ol" | "menu" => "list",
        "li" => "listitem",
        "table" => "table",
        "thead" | "tbody" | "tfoot" => "rowgroup",
        "tr" => "row",
        "td" => "cell",
        "th" => "columnheader",
        "p" => "paragraph",
        "dialog" => "dialog",
        "progress" => "progressbar",
        "hr" => "separator",
        "figure" => "figure",
        "blockquote" => "blockquote",
        "fieldset" => "group",
        "details" => "group",
        "summary" => "button",
        _ => return None,
    };
    Some(role)
}

/// Effective role: explicit `role` attribute (first token) wins;
/// `none`/`presentation` means no role.
pub fn effective_role(element: &VElement) -> Option<String> {
    if let Some(role) = element.attr("role") {
        let first = role.split_whitespace().next().unwrap_or("");
        if first.eq_ignore_ascii_case("none") || first.eq_ignore_ascii_case("presentation") {
            return None;
        }
        if !first.is_empty() {
            return Some(first.to_ascii_lowercase());
        }
    }
    implicit_role(element).map(str::to_string)
}

#[derive(Clone)]
struct Entry {
    element: VElement,
    path: Vec<usize>,
    ancestors: Vec<VElement>,
    hidden_in_tree: bool,
}

fn collect(root: &VNode) -> Vec<Entry> {
    fn walk(
        node: &VNode,
        path: &mut Vec<usize>,
        ancestors: &mut Vec<VElement>,
        hidden: bool,
        out: &mut Vec<Entry>,
    ) {
        match node {
            VNode::Element(element) => {
                if element.tag == "script" || element.tag == "style" {
                    return;
                }
                let hidden = hidden || element.is_hidden_self();
                out.push(Entry {
                    element: element.clone(),
                    path: path.clone(),
                    ancestors: ancestors.clone(),
                    hidden_in_tree: hidden,
                });
                // Ancestors are kept shallow (no children) — queries
                // only need their tag/attrs/text for labels.
                let mut shallow = element.clone();
                shallow
                    .children
                    .retain(|child| matches!(child, VNode::Text(_)));
                ancestors.push(shallow);
                for (index, child) in element.children.iter().enumerate() {
                    path.push(index);
                    walk(child, path, ancestors, hidden, out);
                    path.pop();
                }
                ancestors.pop();
            }
            VNode::Fragment(children) => {
                for (index, child) in children.iter().enumerate() {
                    path.push(index);
                    walk(child, path, ancestors, hidden, out);
                    path.pop();
                }
            }
            VNode::Empty | VNode::Text(_) => {}
        }
    }
    let mut out = Vec::new();
    walk(root, &mut Vec::new(), &mut Vec::new(), false, &mut out);
    out
}

fn label_text_for(entry: &Entry, entries: &[Entry]) -> Option<String> {
    if let Some(id) = entry.element.id() {
        for candidate in entries {
            if candidate.element.tag == "label" && candidate.element.attr("for") == Some(id) {
                let text = candidate.element.text_content();
                if !text.is_empty() {
                    return Some(text);
                }
            }
        }
    }
    for ancestor in entry.ancestors.iter().rev() {
        if ancestor.tag == "label" {
            let text = ancestor.own_text();
            if !text.is_empty() {
                return Some(text);
            }
        }
    }
    None
}

/// Accessible name of an element within a tree, following this
/// precedence (a practical subset of the accName algorithm):
/// `aria-label` → `aria-labelledby` targets → `alt` (images) →
/// `value` (button-like inputs) → associated `<label>` →
/// `placeholder` (text inputs, a common fallback) → text content
/// (for roles named by content: button, link, heading, …) → `title`.
pub fn accessible_name(root: &VNode, element: &VElement) -> Option<String> {
    let entries = collect(root);
    let entry = entries.iter().find(|entry| {
        entry.element.tag == element.tag
            && entry.element.attrs == element.attrs
            && entry.element.children.len() == element.children.len()
    });
    match entry {
        Some(entry) => compute_accessible_name(entry, &entries),
        None => compute_accessible_name(
            &Entry {
                element: element.clone(),
                path: Vec::new(),
                ancestors: Vec::new(),
                hidden_in_tree: element.is_hidden_self(),
            },
            &entries,
        ),
    }
}

fn compute_accessible_name(entry: &Entry, entries: &[Entry]) -> Option<String> {
    let element = &entry.element;
    if let Some(label) = element.attr("aria-label") {
        let label = normalize_space(label);
        if !label.is_empty() {
            return Some(label);
        }
    }
    if let Some(ids) = element.attr("aria-labelledby") {
        let parts: Vec<String> = ids
            .split_whitespace()
            .filter_map(|id| {
                entries
                    .iter()
                    .find(|candidate| candidate.element.id() == Some(id))
                    .map(|candidate| candidate.element.text_content())
            })
            .filter(|text| !text.is_empty())
            .collect();
        if !parts.is_empty() {
            return Some(parts.join(" "));
        }
    }
    if element.tag == "img" || element.tag == "area" {
        if let Some(alt) = element.attr("alt") {
            let alt = normalize_space(alt);
            if !alt.is_empty() {
                return Some(alt);
            }
        }
    }
    if element.tag == "input" {
        let kind = element.attr("type").unwrap_or("text").to_ascii_lowercase();
        if matches!(kind.as_str(), "submit" | "button" | "reset") {
            if let Some(value) = element.attr("value") {
                let value = normalize_space(value);
                if !value.is_empty() {
                    return Some(value);
                }
            }
            if kind == "submit" {
                return Some("Submit".to_string());
            }
        }
        if kind == "image" {
            if let Some(alt) = element.attr("alt") {
                let alt = normalize_space(alt);
                if !alt.is_empty() {
                    return Some(alt);
                }
            }
        }
    }
    if let Some(label) = label_text_for(entry, entries) {
        return Some(label);
    }
    if matches!(element.tag.as_str(), "input" | "textarea") {
        if let Some(placeholder) = element.attr("placeholder") {
            let placeholder = normalize_space(placeholder);
            if !placeholder.is_empty() {
                return Some(placeholder);
            }
        }
    }
    let role = effective_role(element);
    let named_by_content = matches!(
        role.as_deref(),
        Some(
            "button"
                | "link"
                | "heading"
                | "option"
                | "tab"
                | "menuitem"
                | "treeitem"
                | "cell"
                | "columnheader"
                | "rowheader"
        )
    ) || matches!(element.tag.as_str(), "button" | "summary" | "legend");
    if named_by_content {
        let text = element.text_content();
        if !text.is_empty() {
            return Some(text);
        }
    }
    if let Some(title) = element.attr("title") {
        let title = normalize_space(title);
        if !title.is_empty() {
            return Some(title);
        }
    }
    None
}

fn to_elements(entries: Vec<Entry>, all: &[Entry]) -> Vec<Element> {
    entries
        .into_iter()
        .map(|entry| Element {
            role: effective_role(&entry.element),
            accessible_name: compute_accessible_name(&entry, all),
            label_text: label_text_for(&entry, all),
            element: entry.element,
            path: entry.path,
            hidden_in_tree: entry.hidden_in_tree,
        })
        .collect()
}

fn is_ancestor_of(ancestor: &[usize], path: &[usize]) -> bool {
    path.len() > ancestor.len() && path[..ancestor.len()] == *ancestor
}

/// Options for a role query.
#[derive(Clone, Debug)]
pub struct RoleQuery {
    /// Role name, e.g. `"button"`.
    pub role: String,
    /// Accessible-name matcher, if any.
    pub name: Option<TextMatch>,
    /// Include hidden elements (default: excluded, like Testing
    /// Library's `getByRole`).
    pub include_hidden: bool,
}

impl RoleQuery {
    /// A role query with no name filter.
    pub fn new(role: impl Into<String>) -> Self {
        Self {
            role: role.into(),
            name: None,
            include_hidden: false,
        }
    }

    /// Filter by accessible name.
    pub fn name(mut self, name: impl Into<TextMatch>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Also match hidden elements.
    pub fn include_hidden(mut self, include: bool) -> Self {
        self.include_hidden = include;
        self
    }

    fn describe(&self) -> String {
        match &self.name {
            Some(name) => format!(
                "role {:?} with accessible name {}",
                self.role,
                name.describe()
            ),
            None => format!("role {:?}", self.role),
        }
    }
}

/// All elements whose text content matches, keeping only the deepest
/// matches (an ancestor whose text matches only because a descendant's
/// does is dropped). Hidden elements are included.
pub fn get_all_by_text(root: &VNode, matcher: impl Into<TextMatch>) -> Vec<Element> {
    let matcher = matcher.into();
    let entries = collect(root);
    let matched: Vec<Entry> = entries
        .iter()
        .filter(|entry| matcher.matches(&entry.element.text_content()))
        .map(clone_entry)
        .collect();
    let deepest: Vec<Entry> = matched
        .iter()
        .filter(|entry| {
            !matched
                .iter()
                .any(|other| is_ancestor_of(&entry.path, &other.path))
        })
        .map(clone_entry)
        .collect();
    to_elements(deepest, &entries)
}

fn clone_entry(entry: &Entry) -> Entry {
    Entry {
        element: entry.element.clone(),
        path: entry.path.clone(),
        ancestors: entry.ancestors.clone(),
        hidden_in_tree: entry.hidden_in_tree,
    }
}

/// All elements matching a role query.
pub fn get_all_by_role(root: &VNode, query: &RoleQuery) -> Vec<Element> {
    let entries = collect(root);
    let matched: Vec<Entry> = entries
        .iter()
        .filter(|entry| query.include_hidden || !entry.hidden_in_tree)
        .filter(|entry| {
            effective_role(&entry.element)
                .is_some_and(|role| role.eq_ignore_ascii_case(&query.role))
        })
        .filter(|entry| match &query.name {
            None => true,
            Some(name) => compute_accessible_name(entry, &entries)
                .is_some_and(|accessible| name.matches(&accessible)),
        })
        .map(clone_entry)
        .collect();
    to_elements(matched, &entries)
}

/// All form controls whose associated label (or `aria-label`) matches.
pub fn get_all_by_label_text(root: &VNode, matcher: impl Into<TextMatch>) -> Vec<Element> {
    let matcher = matcher.into();
    let entries = collect(root);
    let matched: Vec<Entry> = entries
        .iter()
        .filter(|entry| entry.element.tag != "label")
        .filter(|entry| {
            label_text_for(entry, &entries).is_some_and(|label| matcher.matches(&label))
                || entry
                    .element
                    .attr("aria-label")
                    .is_some_and(|label| matcher.matches(label))
        })
        .map(clone_entry)
        .collect();
    to_elements(matched, &entries)
}

/// All elements with a matching `placeholder`.
pub fn get_all_by_placeholder(root: &VNode, matcher: impl Into<TextMatch>) -> Vec<Element> {
    let matcher = matcher.into();
    let entries = collect(root);
    let matched: Vec<Entry> = entries
        .iter()
        .filter(|entry| {
            entry
                .element
                .attr("placeholder")
                .is_some_and(|placeholder| matcher.matches(placeholder))
        })
        .map(clone_entry)
        .collect();
    to_elements(matched, &entries)
}

/// All elements with `data-testid` equal to `test_id`.
pub fn get_all_by_test_id(root: &VNode, test_id: &str) -> Vec<Element> {
    let entries = collect(root);
    let matched: Vec<Entry> = entries
        .iter()
        .filter(|entry| entry.element.test_id() == Some(test_id))
        .map(clone_entry)
        .collect();
    to_elements(matched, &entries)
}

/// All elements with the given tag.
pub fn get_all_by_tag(root: &VNode, tag: &str) -> Vec<Element> {
    let entries = collect(root);
    let matched: Vec<Entry> = entries
        .iter()
        .filter(|entry| entry.element.tag.eq_ignore_ascii_case(tag))
        .map(clone_entry)
        .collect();
    to_elements(matched, &entries)
}

/// All elements carrying the given class.
pub fn get_all_by_class(root: &VNode, class: &str) -> Vec<Element> {
    let entries = collect(root);
    let matched: Vec<Entry> = entries
        .iter()
        .filter(|entry| entry.element.has_class(class))
        .map(clone_entry)
        .collect();
    to_elements(matched, &entries)
}

/// All elements with the given `id`.
pub fn get_all_by_id(root: &VNode, id: &str) -> Vec<Element> {
    let entries = collect(root);
    let matched: Vec<Entry> = entries
        .iter()
        .filter(|entry| entry.element.id() == Some(id))
        .map(clone_entry)
        .collect();
    to_elements(matched, &entries)
}

/// All elements with attribute `name`, optionally with an exact value.
pub fn get_all_by_attr(root: &VNode, name: &str, value: Option<&str>) -> Vec<Element> {
    let entries = collect(root);
    let matched: Vec<Entry> = entries
        .iter()
        .filter(|entry| match value {
            Some(value) => entry.element.attr(name) == Some(value),
            None => entry.element.has_attr(name),
        })
        .map(clone_entry)
        .collect();
    to_elements(matched, &entries)
}

/// Why a `get_by_*` / `query_by_*` lookup failed.
#[derive(Clone, Debug)]
pub struct QueryError {
    /// Human-readable message, including the pretty-printed tree.
    pub message: String,
}

impl fmt::Display for QueryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for QueryError {}

fn summarize(elements: &[Element]) -> String {
    elements
        .iter()
        .map(|element| {
            let first_line = element.pretty().lines().next().unwrap_or("").to_string();
            format!("  - {first_line} (path {:?})", element.path)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Resolve a match list to exactly one element, with a Testing
/// Library-style failure message showing the whole tree.
pub fn exactly_one(
    root: &VNode,
    description: &str,
    mut matches: Vec<Element>,
) -> Result<Element, QueryError> {
    match matches.len() {
        1 => Ok(matches.remove(0)),
        0 => Err(QueryError {
            message: format!(
                "unable to find an element with {description}\n\nTree:\n{}",
                pretty(root)
            ),
        }),
        count => Err(QueryError {
            message: format!(
                "found {count} elements with {description}, expected exactly one:\n{}\n\nTree:\n{}",
                summarize(&matches),
                pretty(root)
            ),
        }),
    }
}

/// Resolve a match list to `Option`: none is fine, many is an error.
pub fn at_most_one(
    root: &VNode,
    description: &str,
    mut matches: Vec<Element>,
) -> Result<Option<Element>, QueryError> {
    match matches.len() {
        0 => Ok(None),
        1 => Ok(Some(matches.remove(0))),
        count => Err(QueryError {
            message: format!(
                "found {count} elements with {description}, expected at most one:\n{}\n\nTree:\n{}",
                summarize(&matches),
                pretty(root)
            ),
        }),
    }
}

// The get/query wrappers below are written out (rather than macro'd)
// so each has a clear signature and doc comment.

/// Exactly one element with matching text; panics with the tree shown.
pub fn get_by_text(root: &VNode, matcher: impl Into<TextMatch>) -> Element {
    let matcher = matcher.into();
    let description = format!("text {}", matcher.describe());
    exactly_one(root, &description, get_all_by_text(root, matcher))
        .unwrap_or_else(|error| panic!("{}", error.message))
}

/// Zero or one element with matching text; panics on multiple.
pub fn query_by_text(root: &VNode, matcher: impl Into<TextMatch>) -> Option<Element> {
    let matcher = matcher.into();
    let description = format!("text {}", matcher.describe());
    at_most_one(root, &description, get_all_by_text(root, matcher))
        .unwrap_or_else(|error| panic!("{}", error.message))
}

/// Exactly one element matching a role query; panics with the tree shown.
pub fn get_by_role(root: &VNode, query: &RoleQuery) -> Element {
    exactly_one(root, &query.describe(), get_all_by_role(root, query))
        .unwrap_or_else(|error| panic!("{}", error.message))
}

/// Zero or one element matching a role query; panics on multiple.
pub fn query_by_role(root: &VNode, query: &RoleQuery) -> Option<Element> {
    at_most_one(root, &query.describe(), get_all_by_role(root, query))
        .unwrap_or_else(|error| panic!("{}", error.message))
}

/// Exactly one control with matching label text; panics otherwise.
pub fn get_by_label_text(root: &VNode, matcher: impl Into<TextMatch>) -> Element {
    let matcher = matcher.into();
    let description = format!("label text {}", matcher.describe());
    exactly_one(root, &description, get_all_by_label_text(root, matcher))
        .unwrap_or_else(|error| panic!("{}", error.message))
}

/// Zero or one control with matching label text; panics on multiple.
pub fn query_by_label_text(root: &VNode, matcher: impl Into<TextMatch>) -> Option<Element> {
    let matcher = matcher.into();
    let description = format!("label text {}", matcher.describe());
    at_most_one(root, &description, get_all_by_label_text(root, matcher))
        .unwrap_or_else(|error| panic!("{}", error.message))
}

/// Exactly one element with matching placeholder; panics otherwise.
pub fn get_by_placeholder(root: &VNode, matcher: impl Into<TextMatch>) -> Element {
    let matcher = matcher.into();
    let description = format!("placeholder {}", matcher.describe());
    exactly_one(root, &description, get_all_by_placeholder(root, matcher))
        .unwrap_or_else(|error| panic!("{}", error.message))
}

/// Zero or one element with matching placeholder; panics on multiple.
pub fn query_by_placeholder(root: &VNode, matcher: impl Into<TextMatch>) -> Option<Element> {
    let matcher = matcher.into();
    let description = format!("placeholder {}", matcher.describe());
    at_most_one(root, &description, get_all_by_placeholder(root, matcher))
        .unwrap_or_else(|error| panic!("{}", error.message))
}

/// Exactly one element with this `data-testid`; panics otherwise.
pub fn get_by_test_id(root: &VNode, test_id: &str) -> Element {
    exactly_one(
        root,
        &format!("data-testid {test_id:?}"),
        get_all_by_test_id(root, test_id),
    )
    .unwrap_or_else(|error| panic!("{}", error.message))
}

/// Zero or one element with this `data-testid`; panics on multiple.
pub fn query_by_test_id(root: &VNode, test_id: &str) -> Option<Element> {
    at_most_one(
        root,
        &format!("data-testid {test_id:?}"),
        get_all_by_test_id(root, test_id),
    )
    .unwrap_or_else(|error| panic!("{}", error.message))
}

/// Exactly one element with this tag; panics otherwise.
pub fn get_by_tag(root: &VNode, tag: &str) -> Element {
    exactly_one(root, &format!("tag <{tag}>"), get_all_by_tag(root, tag))
        .unwrap_or_else(|error| panic!("{}", error.message))
}

/// Zero or one element with this tag; panics on multiple.
pub fn query_by_tag(root: &VNode, tag: &str) -> Option<Element> {
    at_most_one(root, &format!("tag <{tag}>"), get_all_by_tag(root, tag))
        .unwrap_or_else(|error| panic!("{}", error.message))
}

/// Exactly one element with this class; panics otherwise.
pub fn get_by_class(root: &VNode, class: &str) -> Element {
    exactly_one(
        root,
        &format!("class {class:?}"),
        get_all_by_class(root, class),
    )
    .unwrap_or_else(|error| panic!("{}", error.message))
}

/// Zero or one element with this class; panics on multiple.
pub fn query_by_class(root: &VNode, class: &str) -> Option<Element> {
    at_most_one(
        root,
        &format!("class {class:?}"),
        get_all_by_class(root, class),
    )
    .unwrap_or_else(|error| panic!("{}", error.message))
}

/// Exactly one element with this `id`; panics otherwise.
pub fn get_by_id(root: &VNode, id: &str) -> Element {
    exactly_one(root, &format!("id {id:?}"), get_all_by_id(root, id))
        .unwrap_or_else(|error| panic!("{}", error.message))
}

/// Zero or one element with this `id`; panics on multiple.
pub fn query_by_id(root: &VNode, id: &str) -> Option<Element> {
    at_most_one(root, &format!("id {id:?}"), get_all_by_id(root, id))
        .unwrap_or_else(|error| panic!("{}", error.message))
}
