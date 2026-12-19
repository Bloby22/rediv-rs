//! Scheduling batched UI updates.

use std::cell::{Cell, RefCell};

use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen::closure::Closure;

thread_local! {
    static TASKS: RefCell<Vec<Box<dyn FnOnce()>>> = const { RefCell::new(Vec::new()) };
    static FRAME_PENDING: Cell<bool> = const { Cell::new(false) };
}

pub fn schedule(callback: impl FnOnce() + 'static) {
    TASKS.with(|tasks| tasks.borrow_mut().push(Box::new(callback)));
    let should_schedule = FRAME_PENDING.with(|pending| !pending.replace(true));
    if !should_schedule {
        return;
    }

    let flush = Closure::once_into_js(|| {
        FRAME_PENDING.with(|pending| pending.set(false));
        let tasks = TASKS.with(|tasks| std::mem::take(&mut *tasks.borrow_mut()));
        for task in tasks {
            task();
        }
    });
    let Some(window) = web_sys::window() else {
        web_sys::console::error_1(&"requestAnimationFrame is unavailable".into());
        if let Err(error) = js_sys::Function::from(flush).call0(&JsValue::NULL) {
            web_sys::console::error_1(&error);
        }
        return;
    };
    if let Err(error) = window.request_animation_frame(flush.unchecked_ref()) {
        FRAME_PENDING.with(|pending| pending.set(false));
        web_sys::console::error_1(&error);
        if let Err(error) = js_sys::Function::from(flush).call0(&window) {
            web_sys::console::error_1(&error);
        }
    }
}
