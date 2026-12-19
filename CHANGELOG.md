# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
While the version is below 1.0.0, minor releases may contain breaking API
changes; anything breaking is called out under **Changed** or **Removed**
so it can be spotted at a glance.

## [Unreleased]

### Added

- Expanded root documentation: a full README with quick start, feature-flag
  and CLI tables, runtime overview, project-status map and troubleshooting;
  a detailed contributing guide; and fuller security and code-of-conduct
  policies.
- Subfolder organisation where folders had grown crowded: the runtime is
  split into `render/` and `core/` (alongside `state/`, `hooks/`, `events/`,
  `forms/` and `router/`), the compiler gained a `frontend/` folder, and
  public module paths are preserved through re-exports.
- Root project files that were missing from the repository: `Cargo.toml`
  and `Cargo.lock`, `.editorconfig`, `.gitignore`, `rust-toolchain.toml`,
  dual MIT/Apache-2.0 licenses, and the `benches/`, `editors/`, `examples/`
  and `templates/` trees.
- CLI module sources under `src/cli/` (`commands/`, `pipeline/`, `server/`)
  and the counter example and VS Code extension sources.

### Changed

- Repository URL in `Cargo.toml` now points at
  `https://github.com/Bloby22/rediv-rs`.
- The counter example and editor READMEs document build, serve and
  troubleshooting steps instead of assuming prior knowledge.

### Removed

- Placeholder files that contained no implementation or documentation,
  including empty template, script and fixture files and empty root config
  files. The repository now contains only files with real content; planned
  work is tracked in issues rather than stub files.

### Fixed

- Clippy warning in the compiler (`map_or` simplified to `is_some_and`) and
  formatting across the crate (`cargo fmt`).

## [0.1.0]

### Added

- Initial development release.
- `.rsx` compiler: lexer, parser, analysis (components, props, HTML rules,
  accessibility) and code generation to the runtime builder API.
- Browser runtime for WebAssembly: elements, rendering with diffing and
  patching, state hook, signals, store, effects, events, forms and router.
- `rediv` command-line tool skeleton with `init`, `dev`, `build`, `check`,
  `fmt`, `clean`, `doctor` and `tauri` commands.
- Tauri integration and native desktop modules.
- Counter example under `examples/counter` demonstrating state and events.
- VS Code extension sources under `editors/vscode` with syntax highlighting,
  snippets and completions for `.rsx` files.
- Integration tests for the lexer, parser, code generation, analysis,
  source maps, CLI build and WASM target, plus parser and diff benchmarks.

## Adding an entry

When you make a user-visible change, add a line under **[Unreleased]** in
the matching category:

- **Added** — new features, commands, syntax or documentation.
- **Changed** — behaviour changes in existing functionality, including
  breaking changes before 1.0.0.
- **Deprecated** — functionality that still works but is on its way out.
- **Removed** — deleted features, syntax or files.
- **Fixed** — bug fixes.
- **Security** — vulnerability fixes (see [SECURITY.md](SECURITY.md)).

Write entries for users of the project, not as a copy of the commit log:
say what changed for them and, for breaking changes, what they need to do
differently. Purely internal refactors with no visible effect do not need
an entry.

[Unreleased]: https://github.com/Bloby22/rediv-rs/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Bloby22/rediv-rs/releases/tag/v0.1.0
