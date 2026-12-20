//! A tour of the Rediv SDK: print the module catalogue and render a
//! small page fragment from several modules at once.
//!
//! Run with: `cargo run -p rediv-sdk --example sdk_tour`
//! Add `--features full` to see every module enabled.

use rediv_sdk::prelude::*;

fn main() {
    println!("Rediv SDK {VERSION}");
    for module in modules() {
        let mark = if module.enabled { "on " } else { "off" };
        println!(
            "  [{mark}] {:<10} {:<16} {}",
            module.feature, module.crate_name, module.description
        );
    }

    let button = ui::Button::new("Save changes").variant(ui::Variant::Primary);
    let icon = icons::icons::CHECK.svg(icons::IconProps::new().size(16).title("Done"));
    println!("\n{}\n{}", button.to_html(), icon);
    println!("\nslug: {}", slugify("Hello, Rediv SDK!"));
}
