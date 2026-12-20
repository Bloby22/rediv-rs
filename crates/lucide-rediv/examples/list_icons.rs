//! Print every shipped icon name, or one icon's SVG.
//!
//! Run with `cargo run -p lucide-rediv --example list_icons`, or pass a
//! Lucide name to print that icon's markup instead:
//! `cargo run -p lucide-rediv --example list_icons -- arrow-right`.

use lucide_rediv::{IconProps, icons};

fn main() {
    match std::env::args().nth(1) {
        Some(name) => match icons::by_name(&name) {
            Some(icon) => println!("{}", icon.svg(IconProps::new())),
            None => {
                eprintln!("unknown icon: {name}");
                std::process::exit(1);
            }
        },
        None => {
            for icon in icons::ALL {
                println!("{}", icon.name());
            }
            eprintln!("{} icons", icons::ALL.len());
        }
    }
}
