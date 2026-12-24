//! Asynchronous task hook entry point.

use std::future::Future;

/// Spawn a future once, on the component's first render. Later renders drop
/// their future unstarted, so a task that sets state does not restart itself.
pub fn use_future<F>(future: F)
where
    F: Future<Output = ()> + 'static,
{
    if let Some(context) = super::current_context() {
        let (started, _) = context.state(|| false);
        if started.replace(true) {
            return;
        }
    }
    wasm_bindgen_futures::spawn_local(future);
}
