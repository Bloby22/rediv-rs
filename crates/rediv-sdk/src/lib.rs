//! The Rediv SDK: one dependency for the whole Rediv stack.
//!
//! Rediv is split into focused crates (runtime, UI components, router,
//! state, forms, fetch, icons, styling, animation, testing, devtools).
//! This crate re-exports all of them behind feature flags, so an
//! application depends on a single crate and picks what it needs:
//!
//! ```toml
//! [dependencies]
//! rediv-sdk = { path = "crates/rediv-sdk" }              # the `app` preset
//! # rediv-sdk = { path = "crates/rediv-sdk", features = ["full"] }
//! # rediv-sdk = { path = "crates/rediv-sdk", default-features = false,
//! #               features = ["ui", "icons"] }
//! ```
//!
//! Each library is available as a module named after what it does, and
//! [`prelude`] gathers the most common items:
//!
//! ```
//! # #[cfg(all(feature = "core", feature = "ui"))] {
//! use rediv_sdk::prelude::*;
//!
//! let button = ui::Button::new("Save").variant(ui::Variant::Primary);
//! assert!(button.to_html().contains("Save"));
//!
//! let slug = slugify("Hello, Rediv SDK!");
//! assert_eq!(slug, "hello-rediv-sdk");
//! # }
//! ```
//!
//! Feature presets:
//!
//! - `app` (default) — core runtime, UI, router, state, form, fetch,
//!   icons, Tailwind utilities and animation: everything a typical
//!   application ships.
//! - `full` — `app` plus PostCSS, Sass, testing and devtools.
//! - Individual features (`core`, `ui`, `router`, `state`, `form`,
//!   `fetch`, `icons`, `tailwind`, `postcss`, `sass`, `animation`,
//!   `testing`, `devtools`) for a minimal dependency tree.
//!
//! Honest scope: the SDK is a re-export layer, not a new framework. It
//! adds no behaviour of its own beyond [`modules`] (a machine-readable
//! list of what is compiled in) and [`VERSION`]; every API is the API
//! of the underlying crate, documented in that crate's README. The
//! `.rsx` compiler and CLI live in the root `rediv` crate, and the
//! VS Code extension in `editors/vscode` — see `docs/SDK.md` in the
//! repository for the full map.

pub mod prelude;

/// The SDK version, matching this crate's package version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// All 2,199 Lucide icons (`lucide-rediv`).
#[cfg(feature = "icons")]
pub use lucide_rediv as icons;
/// The Rediv runtime and compiler crate (`rediv`).
#[cfg(feature = "core")]
pub use rediv as core_crate;
/// The Rediv runtime and compiler crate (`rediv`).
#[cfg(feature = "core")]
pub use rediv as runtime;
/// Easing, tweens, springs and timelines (`rediv-animation`).
#[cfg(feature = "animation")]
pub use rediv_animation as animation;
/// Developer tools (`rediv-devtools`).
#[cfg(feature = "devtools")]
pub use rediv_devtools as devtools;
/// Fetch-style HTTP client core (`rediv-fetch`).
#[cfg(feature = "fetch")]
pub use rediv_fetch as fetch;
/// Form state and validation (`rediv-form`).
#[cfg(feature = "form")]
pub use rediv_form as form;
/// PostCSS-style CSS processing (`rediv-postcss`).
#[cfg(feature = "postcss")]
pub use rediv_postcss as postcss;
/// Client-side routing (`rediv-router`).
#[cfg(feature = "router")]
pub use rediv_router as router;
/// Sass (SCSS) compiler (`rediv-sass`).
#[cfg(feature = "sass")]
pub use rediv_sass as sass;
/// Reactive state: atoms, derived values, stores (`rediv-state`).
#[cfg(feature = "state")]
pub use rediv_state as state;
/// Tailwind-style utility classes and CSS generation (`rediv-tailwind`).
#[cfg(feature = "tailwind")]
pub use rediv_tailwind as tailwind;
/// Testing utilities (`rediv-testing`).
#[cfg(feature = "testing")]
pub use rediv_testing as testing;
/// UI components and theme tokens (`rediv-ui`).
#[cfg(feature = "ui")]
pub use rediv_ui as ui;

/// One entry of the SDK module catalogue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SdkModule {
    /// Feature flag that enables the module.
    pub feature: &'static str,
    /// Module path under `rediv_sdk::`.
    pub module: &'static str,
    /// The underlying crate name.
    pub crate_name: &'static str,
    /// One-line description of what the module provides.
    pub description: &'static str,
    /// Whether the module is compiled into this build.
    pub enabled: bool,
}

/// The full SDK catalogue: every module, whether enabled or not.
///
/// Useful for `rediv doctor`-style diagnostics and for documentation
/// generators that should not hard-code the crate list.
///
/// ```
/// let enabled: Vec<_> = rediv_sdk::modules()
///     .iter()
///     .filter(|m| m.enabled)
///     .map(|m| m.feature)
///     .collect();
/// assert_eq!(enabled.contains(&"ui"), cfg!(feature = "ui"));
/// ```
pub fn modules() -> &'static [SdkModule] {
    &[
        SdkModule {
            feature: "core",
            module: "runtime",
            crate_name: "rediv",
            description: "Runtime, .rsx compiler and CLI",
            enabled: cfg!(feature = "core"),
        },
        SdkModule {
            feature: "ui",
            module: "ui",
            crate_name: "rediv-ui",
            description: "UI components and theme tokens",
            enabled: cfg!(feature = "ui"),
        },
        SdkModule {
            feature: "router",
            module: "router",
            crate_name: "rediv-router",
            description: "Client-side routing with guards and history",
            enabled: cfg!(feature = "router"),
        },
        SdkModule {
            feature: "state",
            module: "state",
            crate_name: "rediv-state",
            description: "Atoms, derived values, stores, persistence",
            enabled: cfg!(feature = "state"),
        },
        SdkModule {
            feature: "form",
            module: "form",
            crate_name: "rediv-form",
            description: "Form state, validation and field arrays",
            enabled: cfg!(feature = "form"),
        },
        SdkModule {
            feature: "fetch",
            module: "fetch",
            crate_name: "rediv-fetch",
            description: "HTTP requests, JSON, retry, cache, query state",
            enabled: cfg!(feature = "fetch"),
        },
        SdkModule {
            feature: "icons",
            module: "icons",
            crate_name: "lucide-rediv",
            description: "All 2,199 Lucide icons, no custom SVG",
            enabled: cfg!(feature = "icons"),
        },
        SdkModule {
            feature: "tailwind",
            module: "tailwind",
            crate_name: "rediv-tailwind",
            description: "Utility classes and CSS generation",
            enabled: cfg!(feature = "tailwind"),
        },
        SdkModule {
            feature: "postcss",
            module: "postcss",
            crate_name: "rediv-postcss",
            description: "CSS parser, plugin pipeline and transforms",
            enabled: cfg!(feature = "postcss"),
        },
        SdkModule {
            feature: "sass",
            module: "sass",
            crate_name: "rediv-sass",
            description: "SCSS compiler with modules and mixins",
            enabled: cfg!(feature = "sass"),
        },
        SdkModule {
            feature: "animation",
            module: "animation",
            crate_name: "rediv-animation",
            description: "Easing, tweens, springs, keyframes, timelines",
            enabled: cfg!(feature = "animation"),
        },
        SdkModule {
            feature: "testing",
            module: "testing",
            crate_name: "rediv-testing",
            description: "Virtual-tree queries, events, snapshots",
            enabled: cfg!(feature = "testing"),
        },
        SdkModule {
            feature: "devtools",
            module: "devtools",
            crate_name: "rediv-devtools",
            description: "Tree inspection, render profiling, reports",
            enabled: cfg!(feature = "devtools"),
        },
    ]
}

/// Whether a named SDK feature is compiled into this build.
///
/// ```
/// assert_eq!(rediv_sdk::has_module("ui"), cfg!(feature = "ui"));
/// assert!(!rediv_sdk::has_module("i18n"));
/// ```
pub fn has_module(feature: &str) -> bool {
    modules().iter().any(|m| m.feature == feature && m.enabled)
}
