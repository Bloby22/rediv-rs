use std::cell::RefCell;

use rediv_sdk::prelude::MountedApp;
use wasm_bindgen::prelude::*;

mod app {
    include!(concat!(env!("OUT_DIR"), "/portfolio.rs"));
}

thread_local! {
    static APP: RefCell<Option<MountedApp>> = const { RefCell::new(None) };
}

#[wasm_bindgen(start)]
pub fn start() -> std::result::Result<(), JsValue> {
    rediv_sdk::runtime::runtime::panic::set_panic_hook();
    let app = rediv_sdk::runtime::runtime::mount_component("#root", app::render_portfolio)?;
    APP.with(|slot| *slot.borrow_mut() = Some(app));
    Ok(())
}
