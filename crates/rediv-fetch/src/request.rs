//! HTTP methods and the request builder.

use std::fmt;
use std::str::FromStr;
use std::time::Duration;

use crate::error::Error;
use crate::headers::Headers;
use crate::json::Value;

/// An HTTP method.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Method {
    /// `GET`
    Get,
    /// `POST`
    Post,
    /// `PUT`
    Put,
    /// `PATCH`
    Patch,
    /// `DELETE`
    Delete,
    /// `HEAD`
    Head,
    /// `OPTIONS`
    Options,
}

impl Method {
    /// The uppercase wire name, e.g. `"GET"`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Method::Get => "GET",
            Method::Post => "POST",
            Method::Put => "PUT",
            Method::Patch => "PATCH",
            Method::Delete => "DELETE",
            Method::Head => "HEAD",
            Method::Options => "OPTIONS",
        }
    }

    /// Safe methods do not change server state (`GET`, `HEAD`, `OPTIONS`).
    pub fn is_safe(&self) -> bool {
        matches!(self, Method::Get | Method::Head | Method::Options)
    }

    /// Idempotent methods can be repeated with the same effect as one
    /// call, which is what makes them safe to retry automatically.
    pub fn is_idempotent(&self) -> bool {
        matches!(
            self,
            Method::Get | Method::Head | Method::Options | Method::Put | Method::Delete
        )
    }

    /// Whether a request body is meaningful for this method. The browser
    /// Fetch API throws if `GET`/`HEAD` carry a body, so the wasm
    /// transport drops it for those.
    pub fn allows_body(&self) -> bool {
        !matches!(self, Method::Get | Method::Head)
    }
}

impl fmt::Display for Method {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Method {
    type Err = Error;

    /// Case-insensitive: `"get"`, `"Get"` and `"GET"` all parse.
    fn from_str(text: &str) -> Result<Self, Error> {
        match text.to_ascii_uppercase().as_str() {
            "GET" => Ok(Method::Get),
            "POST" => Ok(Method::Post),
            "PUT" => Ok(Method::Put),
            "PATCH" => Ok(Method::Patch),
            "DELETE" => Ok(Method::Delete),
            "HEAD" => Ok(Method::Head),
            "OPTIONS" => Ok(Method::Options),
            _ => Err(Error::InvalidRequest(format!(
                "unknown HTTP method `{text}`"
            ))),
        }
    }
}

/// Percent-encode a string for a URL query component (RFC 3986):
/// everything except unreserved characters `A-Z a-z 0-9 - . _ ~` becomes
/// `%XX`, including space as `%20`.
pub fn percent_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(byte as char);
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// Encode a string as `application/x-www-form-urlencoded`: like
/// [`percent_encode`], except space becomes `+` and `*` stays literal.
pub fn form_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'*' => {
                out.push(byte as char);
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

pub(crate) fn base64_encode(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let first = chunk[0] as u32;
        let second = *chunk.get(1).unwrap_or(&0) as u32;
        let third = *chunk.get(2).unwrap_or(&0) as u32;
        let triple = (first << 16) | (second << 8) | third;
        out.push(ALPHABET[(triple >> 18) as usize & 63] as char);
        out.push(ALPHABET[(triple >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            ALPHABET[(triple >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            ALPHABET[triple as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

/// An HTTP request under construction.
///
/// Build one with the method constructors and chainable setters, then
/// hand it to [`crate::Client::execute`] (native, through a transport)
/// or the wasm `execute` (browser fetch).
///
/// ```
/// use rediv_fetch::{Method, Request, Value};
///
/// let request = Request::post("https://api.example.com/users")
///     .query("notify", "true")
///     .bearer_auth("secret-token")
///     .body_json(&Value::object([("name", "Michal")]));
/// assert_eq!(request.method(), Method::Post);
/// assert_eq!(
///     request.url_with_query(),
///     "https://api.example.com/users?notify=true"
/// );
/// assert_eq!(request.headers().get("authorization"), Some("Bearer secret-token"));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    method: Method,
    url: String,
    query: Vec<(String, String)>,
    headers: Headers,
    body: Option<Vec<u8>>,
    timeout: Option<Duration>,
    cache_key: Option<String>,
}

impl Request {
    /// A request with an explicit method and URL.
    pub fn new(method: Method, url: impl Into<String>) -> Self {
        Request {
            method,
            url: url.into(),
            query: Vec::new(),
            headers: Headers::new(),
            body: None,
            timeout: None,
            cache_key: None,
        }
    }

    /// A `GET` request.
    pub fn get(url: impl Into<String>) -> Self {
        Self::new(Method::Get, url)
    }

    /// A `POST` request.
    pub fn post(url: impl Into<String>) -> Self {
        Self::new(Method::Post, url)
    }

    /// A `PUT` request.
    pub fn put(url: impl Into<String>) -> Self {
        Self::new(Method::Put, url)
    }

    /// A `PATCH` request.
    pub fn patch(url: impl Into<String>) -> Self {
        Self::new(Method::Patch, url)
    }

    /// A `DELETE` request.
    pub fn delete(url: impl Into<String>) -> Self {
        Self::new(Method::Delete, url)
    }

    /// A `HEAD` request.
    pub fn head(url: impl Into<String>) -> Self {
        Self::new(Method::Head, url)
    }

    /// Add a query parameter. Keys and values are percent-encoded when
    /// the URL is assembled; the same key may be added several times.
    pub fn query(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.query.push((key.into(), value.into()));
        self
    }

    /// Set a header, replacing any existing values for that name.
    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.insert(name, value);
        self
    }

    /// Add another value for a header without replacing existing ones.
    pub fn append_header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.append(name, value);
        self
    }

    /// Merge in a whole header collection (appending values).
    pub fn with_headers(mut self, headers: Headers) -> Self {
        for (name, value) in headers.iter() {
            self.headers.append(name.to_string(), value.to_string());
        }
        self
    }

    /// `Authorization: Bearer <token>`.
    pub fn bearer_auth(self, token: &str) -> Self {
        self.header("Authorization", format!("Bearer {token}"))
    }

    /// `Authorization: Basic <base64(user:password)>`.
    pub fn basic_auth(self, user: &str, password: &str) -> Self {
        let credentials = base64_encode(format!("{user}:{password}").as_bytes());
        self.header("Authorization", format!("Basic {credentials}"))
    }

    /// Plain-text body; sets `Content-Type: text/plain; charset=utf-8`.
    pub fn body_text(mut self, text: impl Into<String>) -> Self {
        self.body = Some(text.into().into_bytes());
        self.headers
            .insert("Content-Type", "text/plain; charset=utf-8");
        self
    }

    /// Raw byte body. Does not touch `Content-Type`; set it yourself
    /// with [`Request::header`] if the server needs one.
    pub fn body_bytes(mut self, bytes: impl Into<Vec<u8>>) -> Self {
        self.body = Some(bytes.into());
        self
    }

    /// `application/x-www-form-urlencoded` body from key/value pairs.
    pub fn body_form(
        mut self,
        pairs: impl IntoIterator<Item = (impl AsRef<str>, impl AsRef<str>)>,
    ) -> Self {
        let encoded = pairs
            .into_iter()
            .map(|(key, value)| {
                format!(
                    "{}={}",
                    form_encode(key.as_ref()),
                    form_encode(value.as_ref())
                )
            })
            .collect::<Vec<_>>()
            .join("&");
        self.body = Some(encoded.into_bytes());
        self.headers
            .insert("Content-Type", "application/x-www-form-urlencoded");
        self
    }

    /// JSON body serialized from a [`Value`]; sets
    /// `Content-Type: application/json`.
    pub fn body_json(mut self, value: &Value) -> Self {
        self.body = Some(value.to_json().into_bytes());
        self.headers.insert("Content-Type", "application/json");
        self
    }

    /// JSON body from a string you already have. The string is sent
    /// as-is, without validation; sets `Content-Type: application/json`.
    pub fn body_json_str(mut self, json: impl Into<String>) -> Self {
        self.body = Some(json.into().into_bytes());
        self.headers.insert("Content-Type", "application/json");
        self
    }

    /// Abort the request if it takes longer than `timeout`. Enforced by
    /// the browser transport via `AbortController`; native transports
    /// receive it on the request and may enforce it themselves.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Override the cache key (by default `"<METHOD> <url-with-query>"`).
    pub fn cache_key(mut self, key: impl Into<String>) -> Self {
        self.cache_key = Some(key.into());
        self
    }

    /// The HTTP method.
    pub fn method(&self) -> Method {
        self.method
    }

    /// The URL as given, without the query parameters added via
    /// [`Request::query`]. See [`Request::url_with_query`] for the URL
    /// that is actually requested.
    pub fn url(&self) -> &str {
        &self.url
    }

    /// Query parameters added via [`Request::query`], unencoded.
    pub fn query_params(&self) -> &[(String, String)] {
        &self.query
    }

    /// The request headers.
    pub fn headers(&self) -> &Headers {
        &self.headers
    }

    /// Mutable access to the headers, for interceptors.
    pub fn headers_mut(&mut self) -> &mut Headers {
        &mut self.headers
    }

    /// The raw body bytes, if a body was set.
    pub fn body(&self) -> Option<&[u8]> {
        self.body.as_deref()
    }

    /// The configured timeout, if any.
    pub fn timeout_value(&self) -> Option<Duration> {
        self.timeout
    }

    /// Replace the URL in place (used by interceptors and base-URL
    /// joining).
    pub fn set_url(&mut self, url: impl Into<String>) {
        self.url = url.into();
    }

    /// Replace the method in place (used by interceptors).
    pub fn set_method(&mut self, method: Method) {
        self.method = method;
    }

    /// The full URL to request: base URL plus percent-encoded query
    /// parameters, inserted before any `#fragment`.
    pub fn url_with_query(&self) -> String {
        if self.query.is_empty() {
            return self.url.clone();
        }
        let (base, fragment) = match self.url.split_once('#') {
            Some((base, fragment)) => (base, Some(fragment)),
            None => (self.url.as_str(), None),
        };
        let separator = if base.contains('?') {
            if base.ends_with('?') || base.ends_with('&') {
                ""
            } else {
                "&"
            }
        } else {
            "?"
        };
        let pairs = self
            .query
            .iter()
            .map(|(key, value)| format!("{}={}", percent_encode(key), percent_encode(value)))
            .collect::<Vec<_>>()
            .join("&");
        let mut url = format!("{base}{separator}{pairs}");
        if let Some(fragment) = fragment {
            url.push('#');
            url.push_str(fragment);
        }
        url
    }

    /// The key this request is cached under: the override from
    /// [`Request::cache_key`], or `"<METHOD> <url-with-query>"`.
    pub fn effective_cache_key(&self) -> String {
        match &self.cache_key {
            Some(key) => key.clone(),
            None => format!("{} {}", self.method.as_str(), self.url_with_query()),
        }
    }

    /// Whether a response to this request may be stored in
    /// [`crate::ResponseCache`] (`GET` and `HEAD` only).
    pub fn is_cacheable(&self) -> bool {
        matches!(self.method, Method::Get | Method::Head)
    }
}
