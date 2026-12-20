//! Browser transport: real requests through the Fetch API (wasm32).
//!
//! Written against `js_sys::Reflect` like the Rediv runtime's own HTTP
//! helper, so no `web-sys` feature set is needed. Timeouts use
//! `AbortController` + `setTimeout` when the request sets one.

use std::cell::Cell;
use std::rc::Rc;

use js_sys::{Array, Function, Object, Promise, Reflect, Uint8Array};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

use crate::error::Error;
use crate::headers::Headers;
use crate::request::Request;
use crate::response::Response;
use crate::retry::RetryPolicy;

/// Send one request with the browser Fetch API.
///
/// Any HTTP status is `Ok`, exactly like `fetch`; `Err` means the
/// request never produced a response (network failure, CORS, timeout,
/// abort). Headers and body are sent as built on the [`Request`]
/// (body is dropped for `GET`/`HEAD`, which fetch forbids), and a
/// configured timeout aborts the request via `AbortController`,
/// yielding [`Error::Timeout`].
pub async fn execute(request: Request) -> Result<Response, Error> {
    let global = js_sys::global();
    let fetch: Function = reflect_get(&global, "fetch")?
        .dyn_into()
        .map_err(|_| Error::Transport("global `fetch` is not a function".to_string()))?;

    let options = Object::new();
    reflect_set(&options, "method", &request.method().as_str().into())?;

    let header_pairs = Array::new();
    for (name, value) in request.headers().iter() {
        let pair = Array::new();
        pair.push(&name.into());
        pair.push(&value.into());
        header_pairs.push(&pair);
    }
    reflect_set(&options, "headers", &header_pairs)?;

    if request.method().allows_body() {
        if let Some(body) = request.body() {
            reflect_set(&options, "body", &Uint8Array::from(body))?;
        }
    }

    // Timeout: abort the fetch after the deadline and remember that we
    // did, so the resulting AbortError maps to Error::Timeout.
    let timed_out = Rc::new(Cell::new(false));
    let mut timer: Option<(JsValue, Closure<dyn FnMut()>)> = None;
    if let Some(timeout) = request.timeout_value() {
        if let Ok(controller) = make_abort_controller(&global) {
            if let Ok(signal) = Reflect::get(&controller, &"signal".into()) {
                let _ = Reflect::set(&options, &"signal".into(), &signal);
            }
            let flag = timed_out.clone();
            let abort_target = controller.clone();
            let closure = Closure::once(move || {
                flag.set(true);
                if let Ok(abort) = Reflect::get(&abort_target, &"abort".into()) {
                    if let Ok(abort) = abort.dyn_into::<Function>() {
                        let _ = abort.call0(&abort_target);
                    }
                }
            });
            if let Ok(set_timeout) = reflect_get(&global, "setTimeout") {
                if let Ok(set_timeout) = set_timeout.dyn_into::<Function>() {
                    let millis = timeout.as_secs_f64() * 1000.0;
                    if let Ok(id) = set_timeout.call2(
                        &global,
                        closure.as_ref().unchecked_ref(),
                        &JsValue::from_f64(millis),
                    ) {
                        timer = Some((id, closure));
                    }
                }
            }
        }
    }

    let url = request.url_with_query();
    let promise: Promise = fetch
        .call2(&global, &url.into(), &options)
        .map_err(|error| js_error(&error, timed_out.get()))?
        .dyn_into()
        .map_err(|_| Error::Transport("`fetch` did not return a promise".to_string()))?;

    let js_response = JsFuture::from(promise)
        .await
        .map_err(|error| js_error(&error, timed_out.get()))?;

    if let Some((id, _closure)) = timer.take() {
        if let Ok(clear_timeout) = reflect_get(&global, "clearTimeout") {
            if let Ok(clear_timeout) = clear_timeout.dyn_into::<Function>() {
                let _ = clear_timeout.call1(&global, &id);
            }
        }
    }

    let status = Reflect::get(&js_response, &"status".into())
        .ok()
        .and_then(|value| value.as_f64())
        .ok_or_else(|| Error::Transport("fetch response has no numeric status".to_string()))?
        as u16;

    let headers = read_headers(&js_response);
    let body = read_body(&js_response).await?;

    Ok(Response {
        status,
        headers,
        body,
    })
}

/// Like [`execute`], retrying according to `policy` and waiting between
/// attempts with `setTimeout`. The request is cloned per attempt.
pub async fn execute_with_retry(request: Request, policy: &RetryPolicy) -> Result<Response, Error> {
    let mut attempts_made = 0;
    loop {
        attempts_made += 1;
        match execute(request.clone()).await {
            Ok(response) => {
                if policy.should_retry_status(attempts_made, request.method(), response.status) {
                    let delay = policy.delay_for_response(attempts_made, &response.headers);
                    sleep(delay.as_secs_f64() * 1000.0).await;
                    continue;
                }
                return Ok(response);
            }
            Err(error) => {
                if policy.should_retry_error(attempts_made, request.method(), &error) {
                    let delay = policy.delay_for_attempt(attempts_made);
                    sleep(delay.as_secs_f64() * 1000.0).await;
                    continue;
                }
                return Err(error);
            }
        }
    }
}

async fn sleep(millis: f64) {
    let global = js_sys::global();
    let promise = Promise::new(&mut |resolve, _reject| {
        let callback = Closure::once_into_js(move || {
            let _ = resolve.call0(&JsValue::UNDEFINED);
        });
        if let Ok(set_timeout) = Reflect::get(&global, &"setTimeout".into()) {
            if let Ok(set_timeout) = set_timeout.dyn_into::<Function>() {
                let _ = set_timeout.call2(&global, &callback, &JsValue::from_f64(millis));
            }
        }
    });
    let _ = JsFuture::from(promise).await;
}

fn reflect_get(target: &JsValue, key: &str) -> Result<JsValue, Error> {
    Reflect::get(target, &key.into()).map_err(|_| Error::Transport(format!("cannot read `{key}`")))
}

fn reflect_set(target: &Object, key: &str, value: &JsValue) -> Result<(), Error> {
    Reflect::set(target, &key.into(), value)
        .map(|_| ())
        .map_err(|_| Error::Transport(format!("cannot set `{key}`")))
}

fn make_abort_controller(global: &JsValue) -> Result<JsValue, Error> {
    let constructor: Function = reflect_get(global, "AbortController")?
        .dyn_into()
        .map_err(|_| Error::Transport("`AbortController` is unavailable".to_string()))?;
    Reflect::construct(&constructor, &Array::new())
        .map(|controller| controller.into())
        .map_err(|_| Error::Transport("cannot create AbortController".to_string()))
}

fn read_headers(js_response: &JsValue) -> Headers {
    let mut headers = Headers::new();
    let Ok(js_headers) = Reflect::get(js_response, &"headers".into()) else {
        return headers;
    };
    let Ok(entries_fn) = Reflect::get(&js_headers, &"entries".into()) else {
        return headers;
    };
    let Ok(entries_fn) = entries_fn.dyn_into::<Function>() else {
        return headers;
    };
    let Ok(iterator) = entries_fn.call0(&js_headers) else {
        return headers;
    };
    let Ok(next_fn) = Reflect::get(&iterator, &"next".into()) else {
        return headers;
    };
    let Ok(next_fn) = next_fn.dyn_into::<Function>() else {
        return headers;
    };
    // Bounded loop: a response with more headers than this is not real.
    for _ in 0..10_000 {
        let Ok(step) = next_fn.call0(&iterator) else {
            break;
        };
        let done = Reflect::get(&step, &"done".into())
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(true);
        if done {
            break;
        }
        let Ok(pair) = Reflect::get(&step, &"value".into()) else {
            break;
        };
        let name = Reflect::get(&pair, &JsValue::from_f64(0.0))
            .ok()
            .and_then(|value| value.as_string());
        let value = Reflect::get(&pair, &JsValue::from_f64(1.0))
            .ok()
            .and_then(|value| value.as_string());
        if let (Some(name), Some(value)) = (name, value) {
            headers.append(name, value);
        }
    }
    headers
}

async fn read_body(js_response: &JsValue) -> Result<Vec<u8>, Error> {
    // Prefer arrayBuffer() so binary bodies survive; fall back to text().
    for method in ["arrayBuffer", "text"] {
        let Ok(function) = Reflect::get(js_response, &method.into()) else {
            continue;
        };
        let Ok(function) = function.dyn_into::<Function>() else {
            continue;
        };
        let Ok(promise) = function.call0(js_response) else {
            continue;
        };
        let Ok(promise) = promise.dyn_into::<Promise>() else {
            continue;
        };
        let value = JsFuture::from(promise)
            .await
            .map_err(|error| js_error(&error, false))?;
        if let Some(text) = value.as_string() {
            return Ok(text.into_bytes());
        }
        return Ok(Uint8Array::new(&value).to_vec());
    }
    Err(Error::Transport(
        "fetch response body cannot be read".to_string(),
    ))
}

fn js_error(error: &JsValue, timed_out: bool) -> Error {
    let name = Reflect::get(error, &"name".into())
        .ok()
        .and_then(|value| value.as_string());
    if name.as_deref() == Some("AbortError") {
        return if timed_out {
            Error::Timeout
        } else {
            Error::Aborted
        };
    }
    let message = Reflect::get(error, &"message".into())
        .ok()
        .and_then(|value| value.as_string())
        .or_else(|| error.as_string())
        .unwrap_or_else(|| "fetch failed".to_string());
    Error::Transport(message)
}

/// Fetch JSON and write the outcome into a Rediv `State`, driving the
/// [`crate::QueryState`] machine: `Loading` (keeping previous data)
/// immediately, then `Success` with the parsed JSON or `Error` —
/// including [`Error::Status`] for non-2xx responses.
///
/// Returns immediately; the fetch runs as a spawned local task.
#[cfg(feature = "rediv")]
pub fn spawn_query(
    state: rediv::prelude::State<crate::query::QueryState<crate::json::Value>>,
    request: Request,
) {
    use crate::query::QueryState;

    let previous = state.get().data().cloned();
    state.set(QueryState::Loading {
        previous: previous.clone(),
    });
    wasm_bindgen_futures::spawn_local(async move {
        let now_ms = js_sys::Date::now() as u64;
        let next = match execute(request).await {
            Ok(response) if response.is_success() => match response.json() {
                Ok(data) => QueryState::Success {
                    data,
                    fetched_at_ms: now_ms,
                },
                Err(error) => QueryState::Error {
                    error,
                    previous,
                    failed_at_ms: now_ms,
                },
            },
            Ok(response) => QueryState::Error {
                error: Error::Status {
                    status: response.status,
                    body: response.body,
                },
                previous,
                failed_at_ms: now_ms,
            },
            Err(error) => QueryState::Error {
                error,
                previous,
                failed_at_ms: now_ms,
            },
        };
        state.set(next);
    });
}

/// Create a Rediv `State<QueryState<Value>>` and start fetching JSON
/// into it. Convenience wrapper over [`spawn_query`].
///
/// Every call starts a fetch, so call it once when a component is set
/// up (or keep the returned state and call [`spawn_query`] again to
/// refetch) — calling it on every render would refetch on every render.
#[cfg(feature = "rediv")]
pub fn use_query(
    request: Request,
) -> rediv::prelude::State<crate::query::QueryState<crate::json::Value>> {
    let state = rediv::prelude::use_state(|| crate::query::QueryState::Idle);
    spawn_query(state.clone(), request);
    state
}
