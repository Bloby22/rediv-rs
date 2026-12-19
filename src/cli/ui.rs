//! Terminal output helpers.

pub fn success(_message: &str) {
    println!("\x1b[32m✓\x1b[0m {_message}");
}

pub fn warning(_message: &str) {
    eprintln!("\x1b[33mwarning:\x1b[0m {_message}");
}

pub fn failure(_message: &str) {
    eprintln!("\x1b[31merror:\x1b[0m {_message}");
}
