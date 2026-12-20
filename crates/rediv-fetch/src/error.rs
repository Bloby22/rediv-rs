//! Error type shared by the whole crate.

use std::fmt;

use crate::json::JsonError;

/// Everything that can go wrong while building, sending or decoding a
/// request.
///
/// Note that a non-2xx HTTP status is *not* an error by itself, matching
/// the browser Fetch API: [`crate::Client::execute`] and the wasm
/// `execute` return the response, and
/// [`crate::Response::error_for_status`] turns it into
/// [`Error::Status`] when you want that.
#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    /// The transport failed before a response arrived (DNS, connection
    /// reset, CORS rejection, …). The string is the underlying message.
    Transport(String),
    /// A response arrived but its status was treated as an error, via
    /// [`crate::Response::error_for_status`]. Carries the raw body so
    /// callers can inspect an API's error payload.
    Status {
        /// HTTP status code, e.g. `404`.
        status: u16,
        /// Raw response body bytes.
        body: Vec<u8>,
    },
    /// The response body could not be decoded as requested (invalid
    /// UTF-8 for `text()`, invalid JSON for `json()`).
    Decode(String),
    /// The request exceeded its configured timeout and was aborted.
    Timeout,
    /// The request was aborted for a reason other than the timeout.
    Aborted,
    /// The request itself is invalid and was never sent.
    InvalidRequest(String),
}

impl Error {
    /// The HTTP status code, if this is [`Error::Status`].
    pub fn status(&self) -> Option<u16> {
        match self {
            Error::Status { status, .. } => Some(*status),
            _ => None,
        }
    }

    /// Whether this is a transport-level failure (no response received).
    pub fn is_transport(&self) -> bool {
        matches!(self, Error::Transport(_))
    }

    /// Whether the request timed out.
    pub fn is_timeout(&self) -> bool {
        matches!(self, Error::Timeout)
    }

    /// Whether the request was aborted.
    pub fn is_aborted(&self) -> bool {
        matches!(self, Error::Aborted)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Transport(message) => write!(f, "transport error: {message}"),
            Error::Status { status, body } => {
                write!(f, "HTTP status {status}")?;
                let text = String::from_utf8_lossy(body);
                let text = text.trim();
                if !text.is_empty() {
                    write!(f, ": {text}")?;
                }
                Ok(())
            }
            Error::Decode(message) => write!(f, "decode error: {message}"),
            Error::Timeout => write!(f, "request timed out"),
            Error::Aborted => write!(f, "request aborted"),
            Error::InvalidRequest(message) => write!(f, "invalid request: {message}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<JsonError> for Error {
    fn from(error: JsonError) -> Self {
        Error::Decode(error.to_string())
    }
}

/// Convenience result type for this crate.
pub type Result<T> = std::result::Result<T, Error>;
