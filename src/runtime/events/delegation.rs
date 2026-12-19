//! Event delegation registration.

use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen::closure::Closure;
use web_sys::{Element, EventTarget};

use crate::runtime::node::EventOpts;

pub struct EventListener {
    target: EventTarget,
    event: String,
    callback: Closure<dyn FnMut(web_sys::Event)>,
}

impl Drop for EventListener {
    fn drop(&mut self) {
        if let Err(error) = self.target.remove_event_listener_with_callback(
            &self.event,
            self.callback.as_ref().unchecked_ref(),
        ) {
            web_sys::console::error_1(&error);
        }
    }
}

pub fn delegate(
    root: &Element,
    event: &str,
    options: EventOpts,
    handler: impl FnMut(web_sys::Event) + 'static,
) -> Result<EventListener, JsValue> {
    let callback = Closure::<dyn FnMut(web_sys::Event)>::new(handler);
    let listener_options = web_sys::AddEventListenerOptions::new();
    listener_options.set_capture(options.capture);
    listener_options.set_once(options.once);
    listener_options.set_passive(options.passive);
    root.add_event_listener_with_callback_and_add_event_listener_options(
        event,
        callback.as_ref().unchecked_ref(),
        &listener_options,
    )?;
    Ok(EventListener {
        target: root.clone().into(),
        event: event.to_owned(),
        callback,
    })
}
