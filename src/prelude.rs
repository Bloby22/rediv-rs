//! Commonly used public types and helpers.

pub use crate::error::{Error, Result};
pub use crate::util::{clamp, classes, escape_html, pluralize, slugify, truncate_chars};
pub use crate::version::VERSION;

#[cfg(all(feature = "compiler", not(target_arch = "wasm32")))]
pub use crate::compiler;

#[cfg(all(feature = "cli", not(target_arch = "wasm32")))]
pub use crate::cli;

#[cfg(all(feature = "web", target_arch = "wasm32"))]
pub use crate::runtime;

#[cfg(all(feature = "web", target_arch = "wasm32"))]
pub use crate::runtime::{
    Children, Component, El, Element, EventOpts, IntoNode, Memo, MountedApp, Node, Props, Signal,
    State, Store, el, fragment, hydrate_component, keyed, mount, mount_component, node_ref,
    provide_context, script_node, style_node, text, use_context, use_effect, use_effect_with,
    use_future, use_memo, use_ref, use_state,
};

#[cfg(all(feature = "tauri", target_arch = "wasm32"))]
pub use crate::tauri;

#[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
pub use crate::desktop;
