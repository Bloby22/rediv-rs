//! The SDK prelude: `use rediv_sdk::prelude::*;`
//!
//! Brings in every enabled module under its short name (`ui`, `router`,
//! `state`, …), the runtime's own prelude when `core` is enabled, and
//! the SDK catalogue helpers. Module namespaces are kept instead of
//! flattening every type, so names like `state::Store` and
//! `runtime::Store` never collide.

pub use crate::{SdkModule, VERSION, has_module, modules};

#[cfg(feature = "animation")]
pub use crate::animation;
#[cfg(feature = "devtools")]
pub use crate::devtools;
#[cfg(feature = "fetch")]
pub use crate::fetch;
#[cfg(feature = "form")]
pub use crate::form;
#[cfg(feature = "icons")]
pub use crate::icons;
#[cfg(feature = "postcss")]
pub use crate::postcss;
#[cfg(feature = "router")]
pub use crate::router;
#[cfg(feature = "core")]
pub use crate::runtime;
#[cfg(feature = "core")]
pub use crate::runtime::prelude::*;
#[cfg(feature = "sass")]
pub use crate::sass;
#[cfg(feature = "state")]
pub use crate::state;
#[cfg(feature = "tailwind")]
pub use crate::tailwind;
#[cfg(feature = "testing")]
pub use crate::testing;
#[cfg(feature = "ui")]
pub use crate::ui;
