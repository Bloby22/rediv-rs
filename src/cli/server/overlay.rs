//! Development error overlay data.
//!
//! When a rebuild fails during `rediv dev`, the message is pushed to
//! the browser as a `build-error` live-reload event and the injected
//! client renders it as an overlay; the page itself is not reloaded,
//! so the last working version stays on screen.

#[derive(Debug, Clone)]
pub struct OverlayError {
    pub message: String,
}

impl OverlayError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    /// The server-sent event carrying this error to the browser.
    pub fn to_event(&self) -> String {
        crate::cli::server::livereload::format_event("build-error", &self.message)
    }
}
