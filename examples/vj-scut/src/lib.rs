//! VJ Scut portfolio: a modern mixing and mastering page built with
//! the Rediv SDK crates (`../../crates/rediv-sdk`).
//!
//! - `content` holds the credits, services and links as plain data.
//! - `style` generates theme, utility and keyframe CSS from the
//!   `rediv-ui`, `rediv-tailwind` and `rediv-animation` crates.
//! - `src/main.rsx` is the page component, compiled by `build.rs`
//!   into the runtime builder API (icons from `lucide-rediv`, filter
//!   state from the runtime `use_state` hook).

pub mod content;
pub mod style;

#[cfg(target_arch = "wasm32")]
mod app {
    include!(concat!(env!("OUT_DIR"), "/vj_scut.rs"));
}

#[cfg(target_arch = "wasm32")]
mod entry {
    use std::cell::RefCell;

    use rediv_sdk::prelude::MountedApp;
    use wasm_bindgen::prelude::*;

    thread_local! {
        static APP: RefCell<Option<MountedApp>> = const { RefCell::new(None) };
    }

    #[wasm_bindgen(start)]
    pub fn start() -> std::result::Result<(), JsValue> {
        rediv_sdk::runtime::runtime::panic::set_panic_hook();
        rediv_sdk::runtime::runtime::css::inject_style(
            "vj-scut-generated",
            &crate::style::generated_css(),
        )?;
        let app =
            rediv_sdk::runtime::runtime::mount_component("#root", crate::app::render_vj_scut)?;
        APP.with(|slot| *slot.borrow_mut() = Some(app));
        Ok(())
    }
}
