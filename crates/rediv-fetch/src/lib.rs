//! Fetch-style HTTP for Rediv: request building, JSON, retry, caching
//! and query state, in pure Rust.
//!
//! The core — [`Request`] builder, [`Headers`], [`Response`], the
//! built-in JSON [`Value`] parser/serializer, [`RetryPolicy`],
//! [`ResponseCache`] and the [`Query`] state machine — has **no
//! external dependencies** and works on every target.
//!
//! Sending is split honestly by platform:
//!
//! - **Browser (wasm32):** `execute` performs a real request through
//!   the Fetch API (headers, body, `AbortController` timeout), and
//!   with the default `rediv` feature `use_query`/`spawn_query` write
//!   results into a Rediv `State<QueryState<Value>>`.
//! - **Native:** there is no bundled network transport. [`Client`]
//!   sends through a [`Transport`] you provide — your own HTTP stack,
//!   a closure, or [`MockTransport`] in tests. Interceptors, default
//!   headers, base-URL joining and retrying live in `Client` and work
//!   with any transport.
//!
//! ```
//! use rediv_fetch::{Client, MockTransport, Request, Response, Value};
//!
//! let mock = MockTransport::new();
//! mock.push_response(Response::ok_json(&Value::object([("name", "Michal")])));
//! let client = Client::new(mock.clone())
//!     .with_base_url("https://api.example.com")
//!     .with_default_header("Accept", "application/json");
//!
//! let response = client
//!     .execute(Request::get("/users/1").query("verbose", "true"))
//!     .unwrap()
//!     .error_for_status()
//!     .unwrap();
//! assert_eq!(response.json().unwrap()["name"].as_str(), Some("Michal"));
//! assert_eq!(
//!     mock.last_request().unwrap().url_with_query(),
//!     "https://api.example.com/users/1?verbose=true"
//! );
//! ```

pub mod cache;
pub mod client;
pub mod error;
pub mod headers;
pub mod json;
pub mod query;
pub mod request;
pub mod response;
pub mod retry;

#[cfg(target_arch = "wasm32")]
pub mod browser;

pub use cache::{CacheDecision, ResponseCache, now_ms};
pub use client::{Client, MockTransport, RequestInterceptor, ResponseInterceptor, Transport};
pub use error::{Error, Result};
pub use headers::Headers;
pub use json::{JsonError, Value};
pub use query::{Query, QueryState};
pub use request::{Method, Request, form_encode, percent_encode};
pub use response::{Response, status_text};
pub use retry::{RetryPolicy, retry_after};

#[cfg(target_arch = "wasm32")]
pub use browser::{execute, execute_with_retry};

#[cfg(all(feature = "rediv", target_arch = "wasm32"))]
pub use browser::{spawn_query, use_query};
