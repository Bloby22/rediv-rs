//! Command-line entry point for the `rediv` binary.

fn main() {
    if let Err(error) = rediv::cli::run() {
        eprintln!("rediv: {error}");
        std::process::exit(1);
    }
}
