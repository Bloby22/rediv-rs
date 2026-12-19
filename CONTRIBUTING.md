# Contributing to rediv-rs

Thanks for your interest in rediv-rs! The project is in early development,
which means contributions have outsized impact right now: a bug report with
a minimal `.rsx` example, a failing test, or a documentation fix can shape
the API before it hardens.

This guide covers how to get set up, which checks to run, and how changes
are reviewed. By participating you agree to the
[Code of Conduct](CODE_OF_CONDUCT.md).

## Ways to contribute

- **Report bugs.** Especially compiler crashes, wrong generated code, and
  runtime behaviour that differs from the markup you wrote. A minimal
  reproduction is worth more than a long description.
- **Fix bugs and add tests.** The compiler and runtime have the most surface
  area; integration tests live in `tests/` (`lexer.rs`, `parser.rs`,
  `codegen.rs`, `analyze.rs`, `sourcemap.rs`, `cli_build.rs`, `wasm.rs`).
- **Improve documentation.** The root guides, the counter example README and
  the VS Code extension README are all fair game. If something confused you,
  it will confuse the next person too.
- **Try the examples and the editor extension** and report where the
  experience breaks: unclear errors, missing completions, highlighting gaps.
- **Propose features** in an issue first, so the design can be discussed
  before code is written. Syntax proposals should include example `.rsx`
  and the Rust you expect it to generate.

## Getting set up

Requirements: **Rust 1.85 or newer** (edition 2024). The repository pins a
stable toolchain with the WebAssembly target in `rust-toolchain.toml`, so
rustup will install what is needed on first use.

```sh
git clone https://github.com/Bloby22/rediv-rs.git
cd rediv-rs
rustup target add wasm32-unknown-unknown
```

Depending on what you want to work on:

| Area              | Build / test command                                              |
|-------------------|-------------------------------------------------------------------|
| Compiler and CLI  | `cargo test --no-default-features --features cli`                 |
| Browser runtime   | `cargo check --target wasm32-unknown-unknown`                      |
| Tauri integration | `cargo check --target wasm32-unknown-unknown --features tauri`     |
| Counter example   | See [`examples/counter/README.md`](examples/counter/README.md)    |
| VS Code extension | Open `editors/vscode` in VS Code and press **F5**                 |

Features are target-gated on purpose: `compiler`, `cli` and `desktop` only
build natively, while `web` and `tauri` only build for WebAssembly. If a
module seems missing, check that you are building for the right target
before assuming the code is broken.

## Before opening a pull request

Run the same checks the project uses, and make sure they all pass:

```sh
cargo fmt --check
cargo clippy --no-default-features --features cli -- -D warnings
cargo test --no-default-features --features cli
cargo check --target wasm32-unknown-unknown
```

If you touched the parser or the diff, also run the benchmarks to make sure
you did not introduce an obvious regression:

```sh
cargo bench --no-default-features --features cli
```

## Guidelines

- **Keep changes small and focused.** One fix or feature per pull request is
  easier to review than a large mixed change. Split refactors from behaviour
  changes.
- **Add or update tests** when you change behaviour, especially in the
  compiler and runtime. A bug fix should come with a test that fails without
  it.
- **Update the documentation** when you change public behaviour, syntax or
  CLI commands — the root README, the relevant example README, and the
  changelog entry all count.
- **Match the surrounding code.** Follow the existing module layout
  (`src/compiler/`, `src/runtime/`, `src/cli/` with their subfolders),
  naming and comment style. New code in a crowded folder should get its own
  subfolder rather than making one file huge.
- **No placeholder files.** Do not commit empty modules, stub documents or
  marker comments promising future work. If something is not implemented
  yet, say so in the issue or pull request description instead.
- **Mind both targets.** Code shared between native and WASM builds must
  compile for both; gate target-specific code with `cfg` the way `src/lib.rs`
  does.

## Commit messages

Commit messages are **full English sentences starting with a verb**, for
example:

```text
Add state hook cleanup to the runtime
Fix angle bracket handling in the RSX parser
Update the counter example to persist its count
Refactor the dev server watcher into its own module
```

Please avoid prefixes like `fix:` or `docs:` and terse messages that only
name a file. One file per commit is preferred for documentation and
configuration changes, so each change can be reviewed on its own.

## Pull request process

1. Fork the repository and create a branch from `main`.
2. Make your change, with tests and documentation updates included.
3. Run the checks above and fix anything they flag.
4. Open the pull request with a description that explains **what** changed
   and **why**, links the related issue if there is one, and shows example
   `.rsx` before/after when syntax or generated code is involved.
5. Respond to review feedback with follow-up commits; the maintainer will
   merge once the change is ready.

Reviews focus on correctness, test coverage, and whether the change fits the
project's direction. Early-stage APIs may be reshaped during review — that
is normal, and not a reflection on the contribution.

## Reporting bugs

Open a GitHub issue with:

1. What you expected to happen.
2. What actually happened, including the full error output.
3. A minimal `.rsx` or Rust example that reproduces the problem.
4. Your Rust version (`rustc --version`), feature flags and target platform
   (native or `wasm32-unknown-unknown`).
5. For CLI problems, the exact command you ran and the output of
   `rediv doctor` if you can get it.

For security issues, do **not** open a public issue — follow
[SECURITY.md](SECURITY.md) instead.

## Questions

If you are unsure whether something is a bug, a missing feature or a
misunderstanding, open an issue anyway and say so. At this stage of the
project, "this confused me" is valuable feedback, and it often turns into a
documentation fix or a better error message.

## License

By contributing, you agree that your contributions are dual licensed under
[MIT](LICENSE-MIT) and [Apache-2.0](LICENSE-APACHE), the same terms as the
project itself, without any additional terms or conditions.
