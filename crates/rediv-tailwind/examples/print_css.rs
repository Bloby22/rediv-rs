//! Print the stylesheet for a small component's classes.
//!
//! Run with `cargo run -p rediv-tailwind --example print_css`.

use rediv_tailwind::{cx, generate};

fn main() {
    let card = cx!(
        "flex flex-col gap-4 rounded-xl border border-slate-200 bg-white p-6 shadow-sm",
        "dark:border-slate-800 dark:bg-slate-900",
        "md:flex-row md:items-center",
    );
    let button = cx!(
        "rounded-lg bg-blue-600 px-4 py-2 font-medium text-white",
        "hover:bg-blue-500 focus:outline-none",
    );
    let sheet = generate([card.to_string().as_str(), button.to_string().as_str()]);
    print!("{}", sheet.css);
    if !sheet.unknown.is_empty() {
        eprintln!("unknown classes: {}", sheet.unknown.join(" "));
    }
}
