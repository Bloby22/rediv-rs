//! UI components for Rediv, in pure Rust with no dependencies.
//!
//! The crate is built in layers, so most of it works and is tested on
//! every target, native included:
//!
//! - **Design tokens** — [`Theme`] with semantic colors (light and
//!   dark), a spacing scale, radii and typography, generating CSS
//!   custom properties and a component stylesheet.
//! - **Component builders** — [`Button`], [`Input`], [`Select`],
//!   [`Checkbox`], [`Switch`], [`Badge`], [`Alert`], [`Card`],
//!   [`Avatar`], [`Progress`], [`Spinner`], [`Skeleton`], [`Divider`],
//!   [`Breadcrumb`], [`Tabs`], [`Accordion`], [`Pagination`],
//!   [`Tooltip`], [`Modal`] and a [`ToastQueue`]. Each builder
//!   produces an [`ElementSpec`] (tag, classes, attributes, children
//!   as plain data) that renders to escaped HTML anywhere —
//!   server-side rendering, emails, snapshot tests.
//! - **Pure state logic** — [`TabsState`] keyboard navigation,
//!   [`AccordionState`], [`ModalState`] dismissal rules,
//!   [`pagination_range`] ellipsis computation, [`place_tooltip`]
//!   flip/clamp geometry and toast expiry against an injected clock.
//!   No DOM, fully unit-testable.
//! - **Rediv integration** — on wasm32 with the default `rediv`
//!   feature, the `web` module converts the same builders into
//!   runtime `Node`s with click/input/change handlers attached.
//!
//! Class names are semantic (`btn btn-danger btn-lg`, `input
//! is-invalid`) in the same spirit as utility-class libraries, but
//! standalone: the bundled stylesheet styles them from the theme's
//! CSS variables, no Tailwind required (it also composes fine with
//! `rediv-tailwind` classes added through each builder's `.class(..)`).
//!
//! ```
//! use rediv_ui::{Button, Field, Input, InputType, Size, Variant};
//!
//! let button = Button::new("Delete account")
//!     .variant(Variant::Danger)
//!     .size(Size::Lg);
//! assert_eq!(
//!     button.to_html(),
//!     r#"<button class="btn btn-danger btn-lg" type="button">Delete account</button>"#
//! );
//!
//! // Field wires label + error to the control for assistive tech.
//! let field = Field::new(
//!     "email",
//!     "Email",
//!     Input::new()
//!         .id("email")
//!         .input_type(InputType::Email)
//!         .required(true)
//!         .spec(),
//! )
//! .error("That email looks incomplete");
//! let html = field.to_html();
//! assert!(html.contains(r#"aria-describedby="email-error""#));
//! assert!(html.contains(r#"aria-invalid="true""#));
//! ```
//!
//! Honest scope: this is a component *core*, not a full design
//! system. There is no focus trapping, no portal/overlay manager, no
//! date picker or combobox, and the wasm `web` module is
//! compile-checked for `wasm32-unknown-unknown` while the test suite
//! exercises the native spec/HTML/state layer — browser behavior is
//! not covered by automated tests here. See the README for details.

pub mod common;
pub mod components;
pub mod form;
pub mod html;
pub mod navigation;
pub mod overlay;
pub mod theme;

pub use common::{Size, Variant, class_if, classes};
pub use components::{
    Alert, AlertKind, Avatar, Badge, Button, ButtonType, Card, Divider, Orientation, Progress,
    Skeleton, SkeletonKind, Spinner, avatar_color, avatar_initials, button_classes,
};
pub use form::{Checkbox, Field, Input, InputType, Resize, Select, SelectOption, Switch, Textarea};
pub use html::{Child, ElementSpec, escape_attr, escape_text};
pub use navigation::{
    Accordion, AccordionItem, AccordionState, Breadcrumb, BreadcrumbItem, PageItem, Pagination,
    Placement, Rect, Size2, Tabs, TabsState, Tooltip, TooltipPosition, pagination_range,
    place_tooltip,
};
pub use overlay::{DEFAULT_TOAST_TTL_MS, Modal, ModalState, Toast, ToastQueue};
pub use theme::{
    COMPONENT_CSS, Color, Mode, Radius, SPACING_SCALE, SemanticColors, Theme, Typography, spacing,
    spacing_css,
};

#[cfg(all(feature = "rediv", target_arch = "wasm32"))]
pub mod web;
