use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use rediv_fetch::{
    CacheDecision, Client, Error, Headers, Method, MockTransport, Query, QueryState, Request,
    Response, ResponseCache, RetryPolicy, Value, form_encode, percent_encode,
};

#[test]
fn headers_are_case_insensitive_and_multi_value() {
    let mut headers = Headers::new();
    headers.insert("Content-Type", "text/plain");
    assert_eq!(headers.get("content-type"), Some("text/plain"));
    assert!(headers.contains("CONTENT-TYPE"));

    headers.insert("content-type", "application/json");
    assert_eq!(headers.get_all("Content-Type"), ["application/json"]);

    headers.append("Set-Cookie", "a=1");
    headers.append("set-cookie", "b=2");
    assert_eq!(headers.get_all("SET-COOKIE"), ["a=1", "b=2"]);
    assert_eq!(headers.len(), 3);

    assert_eq!(headers.remove("set-cookie"), 2);
    assert!(!headers.contains("Set-Cookie"));
}

#[test]
fn query_params_are_percent_encoded() {
    let request = Request::get("https://example.com/search")
        .query("q", "příliš & žluťoučký")
        .query("page", "2");
    assert_eq!(
        request.url_with_query(),
        "https://example.com/search?q=p%C5%99%C3%ADli%C5%A1%20%26%20%C5%BElu%C5%A5ou%C4%8Dk%C3%BD&page=2"
    );

    // Existing query string and fragment are handled.
    let request = Request::get("https://example.com/a?x=1#top").query("y", "2");
    assert_eq!(
        request.url_with_query(),
        "https://example.com/a?x=1&y=2#top"
    );

    assert_eq!(percent_encode("a b+c/d~e"), "a%20b%2Bc%2Fd~e");
    assert_eq!(form_encode("a b+c"), "a+b%2Bc");
}

#[test]
fn request_bodies_and_auth_helpers() {
    let request = Request::post("https://example.com/login")
        .body_form([("user", "michal p"), ("pass", "a&b")]);
    assert_eq!(request.body(), Some(&b"user=michal+p&pass=a%26b"[..]));
    assert_eq!(
        request.headers().get("Content-Type"),
        Some("application/x-www-form-urlencoded")
    );

    let request = Request::post("https://example.com").body_json(&Value::object([("ok", true)]));
    assert_eq!(request.body(), Some(&b"{\"ok\":true}"[..]));
    assert_eq!(
        request.headers().get("content-type"),
        Some("application/json")
    );

    let request = Request::get("https://example.com").bearer_auth("tok123");
    assert_eq!(
        request.headers().get("Authorization"),
        Some("Bearer tok123")
    );

    // base64("user:pass") is a well-known value.
    let request = Request::get("https://example.com").basic_auth("user", "pass");
    assert_eq!(
        request.headers().get("Authorization"),
        Some("Basic dXNlcjpwYXNz")
    );

    let request = Request::put("https://example.com")
        .body_bytes(vec![0u8, 159, 146, 150])
        .timeout(Duration::from_secs(3));
    assert_eq!(request.body(), Some(&[0u8, 159, 146, 150][..]));
    assert_eq!(request.timeout_value(), Some(Duration::from_secs(3)));
}

#[test]
fn cache_key_defaults_and_override() {
    let request = Request::get("https://example.com/a").query("x", "1");
    assert_eq!(
        request.effective_cache_key(),
        "GET https://example.com/a?x=1"
    );
    assert!(request.is_cacheable());

    let request = request.cache_key("my-key");
    assert_eq!(request.effective_cache_key(), "my-key");

    assert!(!Request::post("https://example.com").is_cacheable());
}

#[test]
fn method_parsing_and_properties() {
    assert_eq!("get".parse::<Method>().unwrap(), Method::Get);
    assert_eq!("PATCH".parse::<Method>().unwrap(), Method::Patch);
    assert!("FETCH".parse::<Method>().is_err());
    assert!(Method::Get.is_safe() && Method::Get.is_idempotent());
    assert!(!Method::Post.is_idempotent());
    assert!(Method::Delete.is_idempotent());
    assert!(!Method::Get.allows_body());
    assert!(Method::Post.allows_body());
}

#[test]
fn response_classification_and_decoding() {
    assert!(Response::new(200, vec![]).is_success());
    assert!(Response::new(204, vec![]).is_success());
    assert!(Response::new(301, vec![]).is_redirect());
    assert!(Response::new(404, vec![]).is_client_error());
    assert!(Response::new(503, vec![]).is_server_error());
    assert!(Response::new(500, vec![]).is_error());
    assert_eq!(Response::new(404, vec![]).status_text(), "Not Found");

    let response = Response::ok_json(&Value::object([("n", 1)]));
    assert_eq!(response.json().unwrap()["n"].as_i64(), Some(1));
    assert_eq!(response.content_type(), Some("application/json"));

    let response = Response::new(200, vec![0xff, 0xfe]);
    assert!(matches!(response.text(), Err(Error::Decode(_))));
    assert!(response.text_lossy().contains('\u{FFFD}'));

    let error = Response::new(404, b"nope".to_vec())
        .error_for_status()
        .unwrap_err();
    assert_eq!(error.status(), Some(404));
    assert_eq!(error.to_string(), "HTTP status 404: nope");
    assert!(Response::new(302, vec![]).error_for_status().is_ok());
}

#[test]
fn retry_delays_are_exact_without_jitter() {
    let policy = RetryPolicy::new()
        .initial_delay(Duration::from_millis(100))
        .multiplier(2.0)
        .max_delay(Duration::from_millis(500))
        .jitter_ratio(0.0);
    assert_eq!(policy.delay_for_attempt(1), Duration::from_millis(100));
    assert_eq!(policy.delay_for_attempt(2), Duration::from_millis(200));
    assert_eq!(policy.delay_for_attempt(3), Duration::from_millis(400));
    // Capped at max_delay.
    assert_eq!(policy.delay_for_attempt(4), Duration::from_millis(500));
    assert_eq!(policy.delay_for_attempt(10), Duration::from_millis(500));
}

#[test]
fn retry_jitter_is_deterministic_and_bounded() {
    let policy = RetryPolicy::new()
        .initial_delay(Duration::from_millis(1000))
        .max_delay(Duration::from_secs(60))
        .jitter_ratio(0.2)
        .seed(42);
    let first = policy.delay_for_attempt(1);
    assert_eq!(first, policy.delay_for_attempt(1));
    assert!(first >= Duration::from_millis(800));
    assert!(first <= Duration::from_millis(1200));

    // A different seed (almost certainly) diverges somewhere.
    let other = RetryPolicy::new()
        .initial_delay(Duration::from_millis(1000))
        .max_delay(Duration::from_secs(60))
        .jitter_ratio(0.2)
        .seed(7);
    let mine: Vec<_> = (1..=5).map(|a| policy.delay_for_attempt(a)).collect();
    let theirs: Vec<_> = (1..=5).map(|a| other.delay_for_attempt(a)).collect();
    assert_ne!(mine, theirs);
}

#[test]
fn retry_decisions() {
    let policy = RetryPolicy::new().max_attempts(3);
    assert!(policy.should_retry_status(1, Method::Get, 503));
    assert!(policy.should_retry_status(2, Method::Get, 429));
    assert!(!policy.should_retry_status(3, Method::Get, 503)); // exhausted
    assert!(!policy.should_retry_status(1, Method::Get, 404)); // not retryable
    assert!(!policy.should_retry_status(1, Method::Post, 503)); // not idempotent

    let permissive = RetryPolicy::new().retry_non_idempotent(true);
    assert!(permissive.should_retry_status(1, Method::Post, 503));

    assert!(policy.should_retry_error(1, Method::Get, &Error::Transport("reset".to_string())));
    assert!(policy.should_retry_error(1, Method::Get, &Error::Timeout));
    assert!(!policy.should_retry_error(1, Method::Get, &Error::Aborted));
    assert!(!policy.should_retry_error(1, Method::Get, &Error::Decode("bad".to_string())));

    // Retry-After wins when it is longer than the backoff.
    let mut headers = Headers::new();
    headers.insert("Retry-After", "10");
    let policy = RetryPolicy::new()
        .initial_delay(Duration::from_millis(100))
        .jitter_ratio(0.0);
    assert_eq!(
        policy.delay_for_response(1, &headers),
        Duration::from_secs(10)
    );
    assert_eq!(
        policy.delay_for_response(1, &Headers::new()),
        Duration::from_millis(100)
    );
}

#[test]
fn client_applies_base_url_defaults_and_interceptors() {
    let mock = MockTransport::new();
    mock.push_response(Response::ok_text("hi"));
    let client = Client::new(mock.clone())
        .with_base_url("https://api.example.com/v1/")
        .with_default_header("Accept", "application/json")
        .on_request(|request| {
            request
                .headers_mut()
                .insert("Authorization", "Bearer from-interceptor");
        })
        .on_response(|response| {
            response.headers.insert("X-Seen", "yes");
        });

    let response = client.get("/users").unwrap();
    assert_eq!(response.header("x-seen"), Some("yes"));

    let sent = mock.last_request().unwrap();
    assert_eq!(sent.url(), "https://api.example.com/v1/users");
    assert_eq!(sent.headers().get("Accept"), Some("application/json"));
    assert_eq!(
        sent.headers().get("Authorization"),
        Some("Bearer from-interceptor")
    );

    // Absolute URLs bypass the base; explicit headers beat defaults.
    mock.push_response(Response::ok_text("hi"));
    client
        .execute(Request::get("https://other.example.com/x").header("Accept", "text/html"))
        .unwrap();
    let sent = mock.last_request().unwrap();
    assert_eq!(sent.url(), "https://other.example.com/x");
    assert_eq!(sent.headers().get("Accept"), Some("text/html"));
}

#[test]
fn client_retries_without_real_sleeping() {
    let mock = MockTransport::new();
    mock.push_response(Response::new(503, b"busy".to_vec()));
    mock.push_error(Error::Transport("connection reset".to_string()));
    mock.push_response(Response::ok_text("finally"));

    let sleeps = Rc::new(RefCell::new(Vec::new()));
    let recorded = sleeps.clone();
    let client = Client::new(mock.clone())
        .with_retry_policy(
            RetryPolicy::new()
                .max_attempts(3)
                .initial_delay(Duration::from_millis(100))
                .jitter_ratio(0.0),
        )
        .with_sleeper(move |delay| recorded.borrow_mut().push(delay));

    let response = client.get("https://example.com").unwrap();
    assert_eq!(response.text().unwrap(), "finally");
    assert_eq!(mock.request_count(), 3);
    assert_eq!(
        *sleeps.borrow(),
        [Duration::from_millis(100), Duration::from_millis(200)]
    );
}

#[test]
fn client_gives_up_and_does_not_retry_post_by_default() {
    let mock = MockTransport::new();
    mock.push_response(Response::new(503, vec![]));
    mock.push_response(Response::new(503, vec![]));
    let client = Client::new(mock.clone())
        .with_retry_policy(RetryPolicy::new().max_attempts(2).jitter_ratio(0.0))
        .with_sleeper(|_| {});
    // Exhausted retries return the last response, not an error.
    let response = client.get("https://example.com").unwrap();
    assert_eq!(response.status, 503);
    assert_eq!(mock.request_count(), 2);

    let mock = MockTransport::new();
    mock.push_response(Response::new(503, vec![]));
    let client = Client::new(mock.clone())
        .with_retry_policy(RetryPolicy::new().jitter_ratio(0.0))
        .with_sleeper(|_| {});
    let response = client
        .execute(Request::post("https://example.com/submit"))
        .unwrap();
    assert_eq!(response.status, 503);
    assert_eq!(mock.request_count(), 1);
}

#[test]
fn mock_transport_records_and_errors_when_empty() {
    let mock = MockTransport::new();
    let client = Client::new(mock.clone());
    let error = client.get("https://example.com").unwrap_err();
    assert!(error.is_transport());
    assert_eq!(mock.request_count(), 1);
    mock.clear_recorded();
    assert_eq!(mock.request_count(), 0);
}

#[test]
fn cache_fresh_stale_and_expired_with_injected_clock() {
    let mut cache =
        ResponseCache::new(10, Duration::from_secs(60)).with_stale_window(Duration::from_secs(30));
    cache.put("k", Response::ok_text("v1"), 1_000);

    // Within TTL: fresh.
    let decision = cache.lookup("k", 30_000);
    assert!(decision.is_fresh());
    assert_eq!(decision.response().unwrap().text().unwrap(), "v1");
    assert!(!decision.needs_revalidate());

    // Past TTL, inside the stale window: stale but servable.
    let decision = cache.lookup("k", 80_000);
    assert!(matches!(decision, CacheDecision::Stale(_)));
    assert!(decision.needs_revalidate());
    assert_eq!(cache.get_fresh("k", 80_000), None);

    // Past the stale window: gone.
    assert_eq!(cache.lookup("k", 200_000), CacheDecision::Miss);
    assert!(cache.is_empty());
}

#[test]
fn cache_evicts_least_recently_used() {
    let mut cache = ResponseCache::new(2, Duration::from_secs(60));
    cache.put("a", Response::ok_text("a"), 0);
    cache.put("b", Response::ok_text("b"), 0);
    // Touch "a" so "b" becomes least recently used.
    assert!(cache.lookup("a", 1).is_fresh());
    cache.put("c", Response::ok_text("c"), 2);
    assert_eq!(cache.len(), 2);
    assert!(cache.lookup("a", 3).is_fresh());
    assert_eq!(cache.lookup("b", 3), CacheDecision::Miss);
    assert!(cache.lookup("c", 3).is_fresh());

    assert!(cache.invalidate("a"));
    assert!(!cache.invalidate("a"));
    cache.clear();
    assert!(cache.is_empty());
}

#[test]
fn cache_put_response_respects_method_status_and_cache_control() {
    let mut cache = ResponseCache::new(10, Duration::from_secs(60));
    let get = Request::get("https://example.com/a");
    assert!(cache.put_response(&get, &Response::ok_text("x"), 0));
    assert!(cache.lookup("GET https://example.com/a", 1).is_fresh());

    let post = Request::post("https://example.com/a");
    assert!(!cache.put_response(&post, &Response::ok_text("x"), 0));
    assert!(!cache.put_response(&get, &Response::new(500, vec![]), 0));

    let no_store = Response::ok_text("x").with_header("Cache-Control", "no-store");
    assert!(!cache.put_response(&get, &no_store, 0));
}

#[test]
fn query_state_machine_transitions() {
    let mut query: Query<String> = Query::new(Duration::from_secs(30));
    assert!(query.state().is_idle());
    assert!(query.needs_refetch(0));
    assert_eq!(query.data(), None);

    assert!(query.begin_fetch());
    assert!(query.is_loading());
    assert!(!query.begin_fetch()); // already loading: no duplicate fetch
    assert!(!query.needs_refetch(0));

    query.succeed("v1".to_string(), 1_000);
    assert_eq!(query.data().map(String::as_str), Some("v1"));
    assert!(!query.is_stale(20_000));
    assert!(!query.needs_refetch(20_000));
    assert!(query.is_stale(40_000));
    assert!(query.needs_refetch(40_000));
    assert!(query.should_fetch(20_000, true)); // forced
    assert!(!query.should_fetch(20_000, false));

    // Refetch keeps previous data visible, also after an error.
    assert!(query.begin_fetch());
    assert_eq!(query.data().map(String::as_str), Some("v1"));
    query.fail(Error::Transport("down".to_string()), 50_000);
    assert!(query.state().is_error());
    assert_eq!(query.data().map(String::as_str), Some("v1"));
    assert!(query.needs_refetch(50_000));
    match query.state() {
        QueryState::Error { error, .. } => assert!(error.is_transport()),
        other => panic!("expected Error state, got {other:?}"),
    }

    query.reset();
    assert!(query.state().is_idle());
}
