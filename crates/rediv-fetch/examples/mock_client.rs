//! A tour of rediv-fetch against a mock transport — no network needed.
//!
//! Run with `cargo run -p rediv-fetch --example mock_client`.
//! In the browser the same `Request` values go to the wasm `execute`
//! function instead of a `Client`.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use rediv_fetch::{
    CacheDecision, Client, MockTransport, Query, Request, Response, ResponseCache, RetryPolicy,
    Value,
};

fn main() {
    // The mock answers 503 once, then a JSON user. The client retries
    // with backoff; the sleeper records instead of really waiting.
    let mock = MockTransport::new();
    mock.push_response(Response::new(503, b"busy".to_vec()));
    mock.push_response(Response::ok_json(&Value::object([
        ("name", Value::from("Michal")),
        ("role", Value::from("Full Backend Developer")),
    ])));

    let sleeps = Rc::new(RefCell::new(Vec::new()));
    let recorded = sleeps.clone();
    let client = Client::new(mock.clone())
        .with_base_url("https://api.example.com")
        .with_default_header("Accept", "application/json")
        .with_retry_policy(
            RetryPolicy::new()
                .initial_delay(Duration::from_millis(100))
                .jitter_ratio(0.0),
        )
        .with_sleeper(move |delay| recorded.borrow_mut().push(delay));

    let request = Request::get("/users/1").query("verbose", "true");
    let cache_key = request.effective_cache_key();
    let response = client.execute(request).unwrap().error_for_status().unwrap();
    let user = response.json().unwrap();
    println!("user: {} ({})", user["name"], user["role"]);
    println!(
        "attempts: {}, retry delays: {:?}",
        mock.request_count(),
        sleeps.borrow()
    );

    // Cache the response and look it up with an injected clock.
    let mut cache =
        ResponseCache::new(100, Duration::from_secs(60)).with_stale_window(Duration::from_secs(30));
    cache.put(cache_key.clone(), response, 1_000);
    match cache.lookup(&cache_key, 30_000) {
        CacheDecision::Fresh(_) => println!("cache: fresh, skip the network"),
        CacheDecision::Stale(_) => println!("cache: stale, serve + revalidate"),
        CacheDecision::Miss => println!("cache: miss, fetch"),
    }

    // The query state machine a UI would render from.
    let mut query: Query<Value> = Query::new(Duration::from_secs(30));
    query.begin_fetch();
    println!("query loading: {}", query.is_loading());
    query.succeed(user, 1_000);
    println!(
        "query data: {:?}, stale at +40s: {}",
        query.data().map(|value| value["name"].to_string()),
        query.is_stale(41_000)
    );
}
