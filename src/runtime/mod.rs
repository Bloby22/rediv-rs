//! Browser-facing runtime for rendering and updating user interfaces.

pub mod core;
pub mod events;
pub mod forms;
pub mod hooks;
pub mod render;
pub mod router;
pub mod state;

// Preserve flat module paths (crate::runtime::node etc.) after grouping.
pub use core::{context, http, log, panic, scheduler, storage, timers};
pub use render::{component, css, diff, dom, hydrate, mount, node, patch, vdom};

pub use component::{Component, Props};
pub use context::{provide_context, use_context};
pub use hooks::{use_effect, use_effect_with, use_future, use_memo, use_ref};
pub use mount::{MountedApp, hydrate_component, mount, mount_component};
pub use node::{
    Children, El, Element, EventOpts, IntoNode, Node, el, fragment, keyed, node_ref, script_node,
    style_node, text,
};
pub use state::{Memo, Signal, State, Store, use_state};
