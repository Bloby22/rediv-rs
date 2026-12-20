# rediv-fetch

Fetch-style HTTP for [Rediv](../../README.md), in pure Rust.

The core has **no external dependencies** and works on every target:

- **Request builder** — methods, percent-encoded query params, headers,
  text/bytes/form-urlencoded/JSON bodies, bearer and basic auth helpers,
  timeout, cache key.
- **Headers** — case-insensitive, multi-value (`Set-Cookie` and friends).
- **Response** — status classification (`is_success`, `is_redirect`,
  `is_client_error`, `is_server_error`), `text()`, `json()`,
  `error_for_status()`. Like browser fetch, a 404 is a response, not an
  error, until you ask.
- **JSON** — its own parser/serializer (`Value`: null/bool/number/
  string/array/object, full escape and surrogate-pair handling, error
  positions). Numbers are `f64`, like JavaScript. Not a serde
  replacement: no derive, no streaming.
- **Retry policy** — max attempts, exponential backoff with
  deterministic seeded jitter, retryable statuses, idempotent-only by
  default, `Retry-After` support. The policy only returns delays; it
  never sleeps, so tests assert exact timing without waiting.
- **Interceptors** — request/response closure hooks on the client.
- **Response cache** — TTL, max-entries LRU eviction, and
  stale-while-revalidate decisions, with an injected clock.
- **Query state machine** — `Idle`/`Loading`/`Success`/`Error` with
  previous data kept during refetch, staleness checks and refetch
  decisions, ready to render UI from.

## Sending requests — read this part

Where the bytes actually go depends on the platform, and this crate
does not pretend otherwise:

- **Browser (wasm32):** real network through the Fetch API.
  `execute(request)` sends method/headers/body, enforces the request
  timeout with `AbortController`, and parses status, headers and body
  (binary-safe). `execute_with_retry` adds the retry policy. With the
  default `rediv` feature, `use_query(request)` /
  `spawn_query(state, request)` fetch JSON into a Rediv
  `State<QueryState<Value>>` for components.
- **Native:** there is **no bundled network transport** — no HTTP
  stack is pulled in. `Client` sends through a `Transport` trait you
  provide: your own stack, a closure, or `MockTransport` (queued
  responses + request recording) in tests. Base-URL joining, default
  headers, interceptors and retrying live in `Client` and work with
  any transport.

```rust
use rediv_fetch::{Client, MockTransport, Request, Response, Value};

let mock = MockTransport::new();
mock.push_response(Response::ok_json(&Value::object([("name", "Michal")])));
let client = Client::new(mock.clone())
    .with_base_url("https://api.example.com")
    .with_default_header("Accept", "application/json");

let user = client
    .execute(Request::get("/users/1").query("verbose", "true"))
    .unwrap()
    .error_for_status()
    .unwrap()
    .json()
    .unwrap();
assert_eq!(user["name"].as_str(), Some("Michal"));
```

In a Rediv component (wasm32):

```rust
let user = rediv_fetch::use_query(
    rediv_fetch::Request::get("/api/user").bearer_auth(&token),
);
// render from user.get(): Idle / Loading / Success / Error
```

`use_query` starts a fetch on every call, so call it once at component
setup; use `spawn_query(state.clone(), request)` to refetch.

## Example

```sh
cargo run -p rediv-fetch --example mock_client
```

runs the client, retry, cache and query machine against a mock — no
network needed.

## License

MIT OR Apache-2.0, like the rest of Rediv.
