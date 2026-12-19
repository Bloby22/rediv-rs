use std::cell::RefCell;

use rediv::prelude::MountedApp;
use wasm_bindgen::prelude::*;

mod app {
    include!(concat!(env!("OUT_DIR"), "/counter.rs"));
}

thread_local! {
    static APP: RefCell<Option<MountedApp>> = const { RefCell::new(None) };
}

#[wasm_bindgen(start)]
pub fn start() -> std::result::Result<(), JsValue> {
    rediv::runtime::panic::set_panic_hook();

    let app = rediv::runtime::mount_component("#root", app::render_counter)?;

    APP.with(|slot| *slot.borrow_mut() = Some(app));
    Ok(())
}
