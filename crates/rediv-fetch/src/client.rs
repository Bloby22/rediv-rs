//! The synchronous client, its transport trait and a mock transport.
//!
//! On native targets there is no built-in network transport — this
//! crate deliberately pulls in no HTTP stack. [`Transport`] is the seam:
//! implement it over whatever you already use, or use [`MockTransport`]
//! in tests. In the browser, the wasm `execute` function performs real
//! requests through the Fetch API and does not need a transport.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::Duration;

use crate::error::Error;
use crate::headers::Headers;
use crate::request::Request;
use crate::response::Response;
use crate::retry::RetryPolicy;

/// Something that can actually send a request and produce a response.
///
/// Implementations must return `Ok` for any HTTP status (including
/// 404/500), like the browser Fetch API, and reserve `Err` for
/// transport-level failures: [`Error::Transport`], [`Error::Timeout`],
/// [`Error::Aborted`].
pub trait Transport {
    /// Send one request. Called once per attempt when retrying.
    fn send(&self, request: &Request) -> Result<Response, Error>;
}

/// Any closure with the right shape is a transport, which makes ad-hoc
/// fakes in tests one line long.
impl<F> Transport for F
where
    F: Fn(&Request) -> Result<Response, Error>,
{
    fn send(&self, request: &Request) -> Result<Response, Error> {
        self(request)
    }
}

#[derive(Default)]
struct MockState {
    queued: VecDeque<Result<Response, Error>>,
    recorded: Vec<Request>,
}

/// A transport for tests: replies with queued responses/errors in order
/// and records every request it receives.
///
/// Cloning shares the same queue and recording, so keep a clone to
/// assert on afterwards:
///
/// ```
/// use rediv_fetch::{Client, MockTransport, Request, Response};
///
/// let mock = MockTransport::new();
/// mock.push_response(Response::ok_text("hello"));
/// let client = Client::new(mock.clone());
/// let response = client.execute(Request::get("https://example.com")).unwrap();
/// assert_eq!(response.text().unwrap(), "hello");
/// assert_eq!(mock.request_count(), 1);
/// ```
#[derive(Clone, Default)]
pub struct MockTransport {
    state: Rc<RefCell<MockState>>,
}

impl MockTransport {
    /// An empty mock. Sending with nothing queued is a transport error.
    pub fn new() -> Self {
        Self::default()
    }

    /// Queue a response for the next request.
    pub fn push_response(&self, response: Response) {
        self.state.borrow_mut().queued.push_back(Ok(response));
    }

    /// Queue an error for the next request.
    pub fn push_error(&self, error: Error) {
        self.state.borrow_mut().queued.push_back(Err(error));
    }

    /// Every request received so far, in order (clones).
    pub fn requests(&self) -> Vec<Request> {
        self.state.borrow().recorded.clone()
    }

    /// How many requests have been received.
    pub fn request_count(&self) -> usize {
        self.state.borrow().recorded.len()
    }

    /// The most recent request, if any.
    pub fn last_request(&self) -> Option<Request> {
        self.state.borrow().recorded.last().cloned()
    }

    /// Forget recorded requests (the queue is kept).
    pub fn clear_recorded(&self) {
        self.state.borrow_mut().recorded.clear();
    }
}

impl Transport for MockTransport {
    fn send(&self, request: &Request) -> Result<Response, Error> {
        let mut state = self.state.borrow_mut();
        state.recorded.push(request.clone());
        state.queued.pop_front().unwrap_or_else(|| {
            Err(Error::Transport(
                "MockTransport: no queued response".to_string(),
            ))
        })
    }
}

/// A closure that may rewrite a request before it is sent.
pub type RequestInterceptor = Box<dyn Fn(&mut Request)>;

/// A closure that may rewrite the final response before it is returned.
pub type ResponseInterceptor = Box<dyn Fn(&mut Response)>;

/// A synchronous HTTP client over a [`Transport`], with optional base
/// URL, default headers, interceptors and retrying.
///
/// Interceptors are plain closures: request interceptors run once,
/// after base-URL joining and default headers, before the first
/// attempt; response interceptors run once on the final response
/// (after any retries). Typical uses: adding an auth token, logging,
/// normalising error payloads.
pub struct Client<T: Transport> {
    transport: T,
    base_url: Option<String>,
    default_headers: Headers,
    retry_policy: Option<RetryPolicy>,
    request_interceptors: Vec<RequestInterceptor>,
    response_interceptors: Vec<ResponseInterceptor>,
    sleeper: Box<dyn Fn(Duration)>,
}

impl<T: Transport> Client<T> {
    /// A client over `transport`, with no base URL, defaults or retry.
    pub fn new(transport: T) -> Self {
        Client {
            transport,
            base_url: None,
            default_headers: Headers::new(),
            retry_policy: None,
            request_interceptors: Vec::new(),
            response_interceptors: Vec::new(),
            sleeper: Box::new(std::thread::sleep),
        }
    }

    /// Resolve relative request URLs against this base. Absolute URLs
    /// (`http://`, `https://`, protocol-relative `//`) pass through.
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = Some(base_url.into());
        self
    }

    /// A header added to every request that does not already set it.
    pub fn with_default_header(
        mut self,
        name: impl Into<String>,
        value: impl Into<String>,
    ) -> Self {
        self.default_headers.insert(name, value);
        self
    }

    /// Retry failed attempts according to `policy`. Between attempts
    /// the client sleeps (see [`Client::with_sleeper`]).
    pub fn with_retry_policy(mut self, policy: RetryPolicy) -> Self {
        self.retry_policy = Some(policy);
        self
    }

    /// Register a request interceptor (runs in registration order).
    pub fn on_request(mut self, interceptor: impl Fn(&mut Request) + 'static) -> Self {
        self.request_interceptors.push(Box::new(interceptor));
        self
    }

    /// Register a response interceptor (runs in registration order, on
    /// the final response only).
    pub fn on_response(mut self, interceptor: impl Fn(&mut Response) + 'static) -> Self {
        self.response_interceptors.push(Box::new(interceptor));
        self
    }

    /// Replace how the client waits between retry attempts. The
    /// default is `std::thread::sleep`; tests inject a recorder so
    /// they assert delays without actually waiting.
    pub fn with_sleeper(mut self, sleeper: impl Fn(Duration) + 'static) -> Self {
        self.sleeper = Box::new(sleeper);
        self
    }

    /// The underlying transport.
    pub fn transport(&self) -> &T {
        &self.transport
    }

    /// Send a request, retrying if a policy is configured.
    ///
    /// Any HTTP status is `Ok`, like browser fetch; call
    /// [`Response::error_for_status`] on the result if 4xx/5xx should
    /// be errors.
    pub fn execute(&self, mut request: Request) -> Result<Response, Error> {
        if let Some(base_url) = &self.base_url {
            let joined = join_url(base_url, request.url());
            request.set_url(joined);
        }
        for (name, value) in self.default_headers.iter() {
            if !request.headers().contains(name) {
                request
                    .headers_mut()
                    .append(name.to_string(), value.to_string());
            }
        }
        for interceptor in &self.request_interceptors {
            interceptor(&mut request);
        }

        let mut attempts_made = 0;
        loop {
            attempts_made += 1;
            match self.transport.send(&request) {
                Ok(mut response) => {
                    if let Some(policy) = &self.retry_policy {
                        if policy.should_retry_status(
                            attempts_made,
                            request.method(),
                            response.status,
                        ) {
                            let delay = policy.delay_for_response(attempts_made, &response.headers);
                            (self.sleeper)(delay);
                            continue;
                        }
                    }
                    for interceptor in &self.response_interceptors {
                        interceptor(&mut response);
                    }
                    return Ok(response);
                }
                Err(error) => {
                    if let Some(policy) = &self.retry_policy {
                        if policy.should_retry_error(attempts_made, request.method(), &error) {
                            (self.sleeper)(policy.delay_for_attempt(attempts_made));
                            continue;
                        }
                    }
                    return Err(error);
                }
            }
        }
    }

    /// Shorthand for `execute(Request::get(url))`.
    pub fn get(&self, url: impl Into<String>) -> Result<Response, Error> {
        self.execute(Request::get(url))
    }
}

fn join_url(base: &str, url: &str) -> String {
    if url.starts_with("http://") || url.starts_with("https://") || url.starts_with("//") {
        return url.to_string();
    }
    format!(
        "{}/{}",
        base.trim_end_matches('/'),
        url.trim_start_matches('/')
    )
}
