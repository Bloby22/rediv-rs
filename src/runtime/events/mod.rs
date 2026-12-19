//! Browser event types and event delegation.

pub mod delegation;
pub mod input;
pub mod keyboard;
pub mod mouse;

pub use crate::runtime::node::EventOpts;
pub use delegation::EventListener;
