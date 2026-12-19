# Contributing to rediv-rs

Thanks for your interest in rediv-rs! The project is in early development, so
bug reports, small fixes and documentation improvements are especially
welcome.

## Getting set up

Requirements: Rust 1.85 or newer (edition 2024). For the browser runtime you
also need the WASM target:

```sh
git clone https://github.com/Bloby22/rediv-rs.git
cd rediv-rs
rustup target add wasm32-unknown-unknown
```

## Before opening a pull request

Run the same checks the project uses, and make sure they all pass:

```sh
cargo fmt --check
cargo clippy --no-default-features --features cli -- -D warnings
cargo test --no-default-features --features cli
cargo check --target wasm32-unknown-unknown
```

## Guidelines

- **Keep changes small and focused.** One fix or feature per pull request is
  easier to review than a large mixed change.
- **Add or update tests** when you change behaviour, especially in the
  compiler and runtime.
- **Update the documentation** in `docs/` and the relevant README when you
  change public behaviour or syntax.
- **Commit messages** are full English sentences starting with a verb, for
  example: `Add state hook cleanup to the runtime` or
  `Fix angle bracket handling in the RSX parser`. Please avoid prefixes like
  `fix:` or `docs:`.
- **Be respectful** — see the [Code of Conduct](CODE_OF_CONDUCT.md).

## Reporting bugs

Open a GitHub issue with:

1. What you expected to happen.
2. What actually happened (include the full error output).
3. A minimal `.rsx` or Rust example that reproduces the problem.
4. Your Rust version (`rustc --version`) and target platform.

For security issues, do **not** open a public issue — follow
[SECURITY.md](SECURITY.md) instead.

## License

By contributing, you agree that your contributions are dual licensed under
[MIT](LICENSE-MIT) and [Apache-2.0](LICENSE-APACHE), the same terms as the
project itself.
