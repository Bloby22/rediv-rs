# Rediv development tasks. Run `just` to list every recipe.
default:
    @just --list

# Format all Rust code.
fmt:
    cargo fmt --all

# Check formatting without changing files.
fmt-check:
    cargo fmt --all -- --check

# Run Clippy with warnings treated as errors.
clippy:
    cargo clippy --workspace --all-targets --features rediv/cli -- -D warnings

# Run the test suite that works on a native target.
test:
    cargo test --workspace --features rediv/cli

# Type-check the library for the browser target.
check-wasm:
    cargo check --target wasm32-unknown-unknown -p rediv-sdk --features full

# Run every local check that CI is expected to run.
check: fmt-check clippy test check-wasm

# Build the command line interface in release mode.
build:
    cargo build --release --no-default-features --features cli

# Remove build artifacts.
clean:
    cargo clean
