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
git clone https://github.com/rediv-rs/rediv-rs.git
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

## Choosing a first contribution

Good starting points, in roughly increasing order of context needed:

1. **Documentation corrections.** If a claim in the README does not match
   the code, fixing the claim (or the code, with tests) is a real
   contribution. Quote the file and line that disagree.
2. **A failing test for a bug you can reproduce.** Even without a fix, a
   minimal failing test in `tests/` or beside the module turns a vague
   report into work someone can pick up. Note that several files in
   `tests/` and `benches/` are currently empty entry points — filling one
   with real cases is welcome; adding more empty files is not.
3. **CLI argument and config handling** (`src/cli/args.rs`,
   `src/cli/config.rs`): small, native, and already covered by unit tests
   you can imitate.
4. **Runtime builder behaviour** (`src/runtime/render/node.rs`): attribute,
   class, style and event handling, verified through the counter example.
5. **Compiler pieces** (`src/compiler/`): the AST, spans, diagnostics and
   HTML-rule tables exist; the lexer, parser, analysis and code generator
   are the large open areas. Discuss the design in an issue before writing
   a whole stage, so the pieces fit together.

If you are unsure where a change belongs, open an issue describing the
behaviour you want and ask. A short design conversation is cheaper than a
large pull request in the wrong layer.

## Area checklists

### Compiler changes

- Show the input `.rsx`, the generated Rust you expect, and the diagnostic
  (message, span, help text) for invalid input.
- Keep Rust code opaque: the compiler copies expressions through, it does
  not type-check them. Errors that belong to `rustc` should stay `rustc`
  errors with a useful span.
- Cover void elements, boolean attributes, fragments, component calls and
  control flow when your change touches element parsing.
- Never generate `inner_html` from template text or attribute values;
  escaping behaviour needs a test whenever code generation changes.

### Runtime changes

- State what happens on re-render: listeners, node refs, focus, selection
  and uncontrolled input values. The current mounter rebuilds the root, so
  say explicitly if your change preserves or changes that behaviour.
- Hooks must stay positional and panic clearly on a type change at a slot.
- Verify in the counter example in a real browser, not only with
  `cargo check`: mounting, clicking, and unmounting are runtime behaviour.
- Keep the WASM boundary honest — no new JavaScript dependency without a
  design discussion, and no `unsafe` without a comment explaining the
  invariant it relies on.

### CLI changes

- Unknown commands, unknown `tauri` actions and malformed `rediv.toml`
  lines must keep failing with a clear error instead of guessing.
- Commands must not write outside the project root (`dist/`, `.rediv/`)
  or overwrite user files silently; `init` refusing to overwrite is the
  model to follow.
- Forwarding commands (`fmt`, `tauri`, Cargo, `wasm-bindgen`) must surface
  the child process failure, not swallow it.
- Update the README command table and the generated-output table in the
  same pull request when behaviour changes.

### Editor extension changes

- Test highlighting and snippets against `examples/counter/src/main.rsx`
  plus a file using fragments, component tags and control flow.
- Keep the extension dependency-light and document any new setting in
  `editors/vscode/README.md`.

### Documentation changes

- Every behavioural claim should be traceable to code, a test, or a
  command you ran. When the implementation is incomplete, say so in the
  same sentence as the feature, not three sections later.
- Keep internal links pointing at files that exist, and check heading
  anchors after renaming a section.
- Prefer one accurate paragraph over a long speculative one. Planned work
  belongs in an issue or the roadmap, clearly labelled as planned.

## Design proposals

For syntax, API or architecture changes, open an issue with:

1. **Problem** — what cannot be expressed or what goes wrong today, with a
   minimal example.
2. **Proposal** — the `.rsx` or Rust you want to write, and the generated
   code or runtime behaviour you expect.
3. **Alternatives** — what you considered and why it is worse.
4. **Compatibility** — what breaks for existing code, and how a user would
   migrate. Pre-1.0.0 breaking changes are allowed, but they must be
   deliberate and recorded in the changelog.
5. **Scope** — the smallest version that is useful, and what is explicitly
   left for later.

A maintainer response of "not now" or "not in this project" is a complete
answer; it keeps the surface small enough to finish. You are always free
to fork and experiment.

## Pull request description template

Copy this into your pull request and fill it in:

```markdown
## What changed

## Why

## Example (`.rsx` / Rust before and after, if applicable)

## Tests
- [ ] cargo fmt --check
- [ ] cargo clippy --no-default-features --features cli -- -D warnings
- [ ] cargo test --no-default-features --features cli
- [ ] cargo check --target wasm32-unknown-unknown
- [ ] Counter example checked in a browser (if runtime/UI changed)

## Documentation and changelog updated
- [ ] README / guides
- [ ] CHANGELOG.md under [Unreleased]
- [ ] Not needed because:
```

## Bug report template

```markdown
## Expected behaviour

## Actual behaviour (full error output)

## Minimal reproduction (`.rsx` / Rust)

## Environment
- rustc --version:
- Feature flags:
- Target: native / wasm32-unknown-unknown
- Command run and `rediv doctor` output (for CLI problems):
```

## Review expectations

- Reviews check correctness first, then test coverage, then whether the
  change fits the project's direction and current stage.
- Expect questions about re-render behaviour, escaping, target gating and
  documentation accuracy; they are the recurring failure modes of this
  codebase, not a judgement on the contributor.
- Address feedback with follow-up commits so the discussion stays
  readable. Force-pushing your own branch to tidy history is fine before
  review starts; after that, prefer additive commits unless asked.
- If a review stalls, a polite ping on the pull request after a reasonable
  wait is welcome. Maintainers are volunteers and early-stage triage is
  uneven.

## Changelog and breaking changes

Add a user-facing entry under **[Unreleased]** in
[CHANGELOG.md](CHANGELOG.md) for anything a user can observe: new syntax,
commands, flags, behaviour changes, removals and fixes. Write what changed
for the user and, for breaking changes, what they must do differently.
Internal refactors with no visible effect do not need an entry, but a
refactor that moves public module paths does.

## License

By contributing, you agree that your contributions are dual licensed under
[MIT](LICENSE-MIT) and [Apache-2.0](LICENSE-APACHE), the same terms as the
project itself, without any additional terms or conditions.
