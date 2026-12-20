//! HTTP responses and status classification.

use crate::error::Error;
use crate::headers::Headers;
use crate::json::Value;

/// An HTTP response: status, headers and the raw body bytes.
///
/// A non-2xx status is still a successful `Response`, matching the
/// browser Fetch API. Use [`Response::error_for_status`] to convert
/// error statuses into [`Error::Status`].
#[derive(Clone, Debug, PartialEq)]
pub struct Response {
    /// HTTP status code, e.g. `200`.
    pub status: u16,
    /// Response headers (case-insensitive, multi-value).
    pub headers: Headers,
    /// Raw body bytes.
    pub body: Vec<u8>,
}

impl Response {
    /// A response with the given status and body and no headers.
    pub fn new(status: u16, body: impl Into<Vec<u8>>) -> Self {
        Response {
            status,
            headers: Headers::new(),
            body: body.into(),
        }
    }

    /// A `200 OK` response with a text body.
    pub fn ok_text(text: impl Into<String>) -> Self {
        let mut response = Response::new(200, text.into().into_bytes());
        response
            .headers
            .insert("Content-Type", "text/plain; charset=utf-8");
        response
    }

    /// A `200 OK` response with a JSON body.
    pub fn ok_json(value: &Value) -> Self {
        let mut response = Response::new(200, value.to_json().into_bytes());
        response.headers.insert("Content-Type", "application/json");
        response
    }

    /// Replace the headers (builder style).
    pub fn with_headers(mut self, headers: Headers) -> Self {
        self.headers = headers;
        self
    }

    /// Add one header (builder style, replaces existing values).
    pub fn with_header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.insert(name, value);
        self
    }

    /// The first value of a response header, case-insensitively.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name)
    }

    /// The `Content-Type` header, if present.
    pub fn content_type(&self) -> Option<&str> {
        self.headers.get("Content-Type")
    }

    /// The standard reason phrase for the status (`"OK"`, `"Not
    /// Found"`, …), or `""` for codes without a well-known phrase.
    pub fn status_text(&self) -> &'static str {
        status_text(self.status)
    }

    /// 2xx: the request succeeded.
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }

    /// 3xx: redirection. Browsers follow redirects for fetch, so this is
    /// mostly seen through native transports.
    pub fn is_redirect(&self) -> bool {
        (300..400).contains(&self.status)
    }

    /// 4xx: the request was wrong (not found, unauthorized, …).
    pub fn is_client_error(&self) -> bool {
        (400..500).contains(&self.status)
    }

    /// 5xx: the server failed.
    pub fn is_server_error(&self) -> bool {
        (500..600).contains(&self.status)
    }

    /// 4xx or 5xx.
    pub fn is_error(&self) -> bool {
        self.is_client_error() || self.is_server_error()
    }

    /// The body decoded as UTF-8 text.
    pub fn text(&self) -> Result<String, Error> {
        String::from_utf8(self.body.clone())
            .map_err(|error| Error::Decode(format!("body is not valid UTF-8: {error}")))
    }

    /// The body decoded as UTF-8, replacing invalid sequences with
    /// U+FFFD instead of failing.
    pub fn text_lossy(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    /// The body parsed as JSON with this crate's own parser.
    pub fn json(&self) -> Result<Value, Error> {
        let text = self.text()?;
        Ok(Value::parse(&text)?)
    }

    /// `Ok(self)` for 2xx/3xx, otherwise [`Error::Status`] carrying the
    /// status and body.
    pub fn error_for_status(self) -> Result<Self, Error> {
        if self.is_error() {
            Err(Error::Status {
                status: self.status,
                body: self.body,
            })
        } else {
            Ok(self)
        }
    }
}

/// The standard reason phrase for a status code, or `""` if unknown.
pub fn status_text(status: u16) -> &'static str {
    match status {
        100 => "Continue",
        101 => "Switching Protocols",
        200 => "OK",
        201 => "Created",
        202 => "Accepted",
        204 => "No Content",
        206 => "Partial Content",
        301 => "Moved Permanently",
        302 => "Found",
        303 => "See Other",
        304 => "Not Modified",
        307 => "Temporary Redirect",
        308 => "Permanent Redirect",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        408 => "Request Timeout",
        409 => "Conflict",
        410 => "Gone",
        422 => "Unprocessable Entity",
        429 => "Too Many Requests",
        500 => "Internal Server Error",
        501 => "Not Implemented",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        504 => "Gateway Timeout",
        _ => "",
    }
}
