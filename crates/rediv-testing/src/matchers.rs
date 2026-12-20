//! Assertions in the jest-dom spirit: `expect(&element).to_have_class(..)`.
//!
//! Every matcher has a `check_*` form returning `Result<(), String>`
//! with a readable failure (including the pretty-printed element) and
//! a panicking `to_*` form. [`Expect::not`] negates. Presence in the
//! tree (`to_be_in_document`) needs the screen, so it lives on
//! [`crate::Screen`] as `assert_in_document` / `check_in_document`.

use crate::query::{Element, TextMatch};
use crate::vnode::normalize_space;

/// Assertion wrapper around an [`Element`], from [`expect`].
pub struct Expect<'a> {
    element: &'a Element,
    negated: bool,
}

/// Start asserting about an element: `expect(&button).to_be_disabled()`.
pub fn expect(element: &Element) -> Expect<'_> {
    Expect {
        element,
        negated: false,
    }
}

impl<'a> Expect<'a> {
    /// Negate the next assertion: `expect(&el).not().to_be_disabled()`.
    // Jest-style chaining API; implementing `std::ops::Not` instead
    // would force every caller to import the trait for `.not()`.
    #[allow(clippy::should_implement_trait)]
    pub fn not(mut self) -> Self {
        self.negated = !self.negated;
        self
    }

    fn finish(&self, passed: bool, failure: String) -> Result<(), String> {
        if passed != self.negated {
            Ok(())
        } else if self.negated {
            Err(format!(
                "expected element NOT to satisfy the assertion, but it did:\n{}",
                self.element.pretty()
            ))
        } else {
            Err(failure)
        }
    }

    fn assert(&self, result: Result<(), String>) {
        if let Err(message) = result {
            panic!("{message}");
        }
    }

    /// Text content contains the matcher (a plain `&str` is exact —
    /// use [`crate::contains`] for a substring).
    pub fn check_to_have_text_content(&self, matcher: impl Into<TextMatch>) -> Result<(), String> {
        let matcher = matcher.into();
        let actual = self.element.text_content();
        self.finish(
            matcher.matches(&actual),
            format!(
                "expected element to have text content matching {matcher:?}, got {actual:?}:\n{}",
                self.element.pretty()
            ),
        )
    }

    /// Panicking form of [`Expect::check_to_have_text_content`].
    pub fn to_have_text_content(&self, matcher: impl Into<TextMatch>) {
        self.assert(self.check_to_have_text_content(matcher));
    }

    /// Element carries the class.
    pub fn check_to_have_class(&self, class: &str) -> Result<(), String> {
        self.finish(
            self.element.has_class(class),
            format!(
                "expected element to have class {class:?}, classes are {:?}:\n{}",
                self.element.classes(),
                self.element.pretty()
            ),
        )
    }

    /// Panicking form of [`Expect::check_to_have_class`].
    pub fn to_have_class(&self, class: &str) {
        self.assert(self.check_to_have_class(class));
    }

    /// Attribute is present, and equal to `value` when given.
    pub fn check_to_have_attribute(&self, name: &str, value: Option<&str>) -> Result<(), String> {
        let actual = self.element.attr(name);
        let passed = match value {
            Some(expected) => actual == Some(expected),
            None => actual.is_some(),
        };
        self.finish(
            passed,
            format!(
                "expected element to have attribute {name:?}{}, got {actual:?}:\n{}",
                value.map(|v| format!("={v:?}")).unwrap_or_default(),
                self.element.pretty()
            ),
        )
    }

    /// Panicking form of [`Expect::check_to_have_attribute`].
    pub fn to_have_attribute(&self, name: &str, value: Option<&str>) {
        self.assert(self.check_to_have_attribute(name, value));
    }

    /// Element is disabled (`disabled` or `aria-disabled="true"`).
    pub fn check_to_be_disabled(&self) -> Result<(), String> {
        self.finish(
            self.element.is_disabled(),
            format!(
                "expected element to be disabled:\n{}",
                self.element.pretty()
            ),
        )
    }

    /// Panicking form of [`Expect::check_to_be_disabled`].
    pub fn to_be_disabled(&self) {
        self.assert(self.check_to_be_disabled());
    }

    /// Element is not disabled.
    pub fn check_to_be_enabled(&self) -> Result<(), String> {
        self.finish(
            !self.element.is_disabled(),
            format!(
                "expected element to be enabled, but it is disabled:\n{}",
                self.element.pretty()
            ),
        )
    }

    /// Panicking form of [`Expect::check_to_be_enabled`].
    pub fn to_be_enabled(&self) {
        self.assert(self.check_to_be_enabled());
    }

    /// Element and its ancestors are not hidden. Tree-level only —
    /// no layout, so off-screen/zero-size elements still count.
    pub fn check_to_be_visible(&self) -> Result<(), String> {
        self.finish(
            self.element.is_visible(),
            format!(
                "expected element to be visible, but it or an ancestor is hidden:\n{}",
                self.element.pretty()
            ),
        )
    }

    /// Panicking form of [`Expect::check_to_be_visible`].
    pub fn to_be_visible(&self) {
        self.assert(self.check_to_be_visible());
    }

    /// Form value equals `expected` exactly.
    pub fn check_to_have_value(&self, expected: &str) -> Result<(), String> {
        let actual = self.element.value();
        self.finish(
            actual.as_deref() == Some(expected),
            format!(
                "expected element to have value {expected:?}, got {actual:?}:\n{}",
                self.element.pretty()
            ),
        )
    }

    /// Panicking form of [`Expect::check_to_have_value`].
    pub fn to_have_value(&self, expected: &str) {
        self.assert(self.check_to_have_value(expected));
    }

    /// Checkbox/radio is checked.
    pub fn check_to_be_checked(&self) -> Result<(), String> {
        self.finish(
            self.element.has_attr("checked"),
            format!("expected element to be checked:\n{}", self.element.pretty()),
        )
    }

    /// Panicking form of [`Expect::check_to_be_checked`].
    pub fn to_be_checked(&self) {
        self.assert(self.check_to_be_checked());
    }

    /// Effective ARIA role equals `role`.
    pub fn check_to_have_role(&self, role: &str) -> Result<(), String> {
        let actual = self.element.role();
        self.finish(
            actual.is_some_and(|actual| actual.eq_ignore_ascii_case(role)),
            format!(
                "expected element to have role {role:?}, got {actual:?}:\n{}",
                self.element.pretty()
            ),
        )
    }

    /// Panicking form of [`Expect::check_to_have_role`].
    pub fn to_have_role(&self, role: &str) {
        self.assert(self.check_to_have_role(role));
    }

    /// Accessible name matches.
    pub fn check_to_have_accessible_name(
        &self,
        matcher: impl Into<TextMatch>,
    ) -> Result<(), String> {
        let matcher = matcher.into();
        let actual = self.element.accessible_name();
        self.finish(
            actual.is_some_and(|name| matcher.matches(name)),
            format!(
                "expected element to have accessible name matching {matcher:?}, got {actual:?}:\n{}",
                self.element.pretty()
            ),
        )
    }

    /// Panicking form of [`Expect::check_to_have_accessible_name`].
    pub fn to_have_accessible_name(&self, matcher: impl Into<TextMatch>) {
        self.assert(self.check_to_have_accessible_name(matcher));
    }

    /// Element has no element children and no non-whitespace text.
    pub fn check_to_be_empty(&self) -> Result<(), String> {
        let node = self.element.node();
        let passed = node.children.iter().all(|child| {
            matches!(child, crate::vnode::VNode::Text(text) if normalize_space(text).is_empty())
                || matches!(child, crate::vnode::VNode::Empty)
        });
        self.finish(
            passed,
            format!("expected element to be empty:\n{}", self.element.pretty()),
        )
    }

    /// Panicking form of [`Expect::check_to_be_empty`].
    pub fn to_be_empty(&self) {
        self.assert(self.check_to_be_empty());
    }

    /// Element has exactly `count` element children.
    pub fn check_to_have_child_count(&self, count: usize) -> Result<(), String> {
        let actual = self
            .element
            .node()
            .children
            .iter()
            .filter(|child| child.as_element().is_some())
            .count();
        self.finish(
            actual == count,
            format!(
                "expected element to have {count} element children, got {actual}:\n{}",
                self.element.pretty()
            ),
        )
    }

    /// Panicking form of [`Expect::check_to_have_child_count`].
    pub fn to_have_child_count(&self, count: usize) {
        self.assert(self.check_to_have_child_count(count));
    }
}
