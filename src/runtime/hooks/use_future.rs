//! Asynchronous task hook entry point.

use std::future::Future;

pub fn use_future<F>(_future: F)
where
    F: Future<Output = ()> + 'static,
{
    wasm_bindgen_futures::spawn_local(_future);
}
