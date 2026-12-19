//! Shared native application state.

use std::sync::Arc;

pub struct SharedState<T>(Arc<T>);

impl<T> SharedState<T> {
    pub fn new(value: T) -> Self {
        Self(Arc::new(value))
    }

    pub fn get(&self) -> &T {
        &self.0
    }
}
