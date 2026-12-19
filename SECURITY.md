# Security Policy

## Supported versions

rediv-rs is in early development and APIs are still moving. Only the latest
release receives security fixes; older versions are not patched — please
upgrade before reporting, and check whether the issue still reproduces on
the current `main` branch.

| Version | Supported |
|---------|-----------|
| 0.1.x   | ✅        |
| < 0.1   | ❌        |

## Reporting a vulnerability

Please report security issues **privately** to the repository owner through
GitHub instead of opening a public issue, so the problem can be fixed
before it is publicly known. Do not post exploit details, proof-of-concept
payloads or affected-user information in public issues, pull requests or
discussions.

A useful report includes:

- A description of the vulnerability and its impact — what an attacker can
  do, and what they need in order to do it.
- Steps or a minimal example that reproduces it. For compiler issues, the
  smallest `.rsx` file that triggers the problem is ideal; for runtime
  issues, a minimal component or page.
- The affected version or commit, feature flags (`web`, `compiler`, `cli`,
  `tauri`, `desktop`) and target (native or `wasm32-unknown-unknown`).
- Any suggested fix or workaround, if you have one.

You can expect an acknowledgement as soon as the maintainer sees the
report, and follow-up questions if the reproduction is unclear. Please give
the project a reasonable amount of time to publish a fix before disclosing
the issue publicly; if a fix is going to take a while, the maintainer will
say so and agree a disclosure timeline with you.

When a fix ships, it is noted in [CHANGELOG.md](CHANGELOG.md) under
**Security**, and reporters are credited unless they ask not to be.

## Scope

| In scope | Out of scope |
|----------|--------------|
| The `.rsx` compiler (`src/compiler/`) | Vulnerabilities in third-party dependencies — report those upstream; a heads-up here is still welcome if Rediv is affected |
| The browser runtime (`src/runtime/`) | Issues that require already-compromised local access or a malicious build environment |
| The `rediv` CLI and dev server (`src/cli/`) | Social engineering, phishing, or attacks on GitHub accounts |
| Tauri / desktop integration (`src/tauri/`, `src/desktop/`) | Denial of service through intentionally pathological input to your own build, unless it also affects other users |
| The VS Code extension sources (`editors/vscode/`) | Bugs with no security impact — those belong in a public issue |

Examples of issues that **are** security-relevant here: generated code that
lets markup escape its context and inject script into a page, a dev server
that serves files outside the project directory, a CLI command that writes
outside the target path it was given, or runtime code that exposes data
across component or origin boundaries.

## Good-faith research

Testing against your own checkout and your own applications is welcome.
Please do not access, modify or delete other people's data, degrade shared
services, or publish details before a fix is available. Reports made in
good faith under this policy will not be treated as hostile, even if the
issue turns out not to be exploitable.

## Dependency security

Rediv's runtime builds on `wasm-bindgen`, `web-sys`, `js-sys` and related
crates, and the desktop side on Tauri. If you find a vulnerability in one
of those, report it to that project first. If Rediv's use of a dependency
is what makes it exploitable — an unsafe wrapper, a dangerous default, a
missing validation — that part is in scope here, so report it privately as
described above.
