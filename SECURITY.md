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

## Threat model

Rediv has three trust boundaries worth naming explicitly:

1. **Template and application code is trusted.** A `.rsx` file, a
   `build.rs`, and the Rust you compile can run arbitrary code at build
   time and in the page, exactly like any Rust crate. Compiling an
   untrusted project is not a sandbox, and Rediv does not claim to make it
   one.
2. **Data rendered by an application is untrusted.** Text children and
   normal attributes must not become markup. The explicit exceptions are
   `inner_html(...)` and `style_node(...)`; if Rediv ever routes ordinary
   text or attribute values into HTML parsing, that is a vulnerability in
   Rediv, not in the application.
3. **The local development environment is trusted but not careless.** The
   CLI writes inside the project root (`dist/`, `.rediv/`), copies
   `public/` assets verbatim, and the dev server serves `dist/` on
   `127.0.0.1:8080`. A command that writes outside the project, a server
   that serves files outside `dist/`, or a scaffold that overwrites
   existing files would each break this boundary and are in scope.

Out of scope by the same logic: a malicious application harming its own
users with code the author wrote, secrets a developer places in `public/`,
and attacks that require already-compromised local access. If you are
unsure which side of a boundary an issue falls on, report it privately and
let the maintainer decide.

## Report template

```markdown
## Summary

## Impact (what an attacker can do, and what they need first)

## Affected version / commit, feature flags and target

## Minimal reproduction (smallest `.rsx` / Rust / project that triggers it)

## Suggested fix or workaround, if any

## Disclosure preference (credit name, or anonymous)
```

Please do not include other people's personal data, credentials, or
payloads aimed at third-party sites in a report. A local reproduction
against your own checkout is enough.

## Disclosure process

1. **Report privately** through GitHub to the repository owner.
2. **Acknowledgement** as soon as the maintainer sees it, with follow-up
   questions if the reproduction is unclear.
3. **Fix and release.** The fix is prepared without public detail, then
   released and recorded in [CHANGELOG.md](CHANGELOG.md) under
   **Security**.
4. **Credit** for the reporter unless they ask not to be named.
5. **Public disclosure** after a fix is available, on a timeline agreed
   with the reporter. If a fix will take a long time, the maintainer will
   say so early rather than leaving the report in silence.

Because only the latest 0.1.x release is supported, the fix may ship as a
new patch or minor release rather than a backport; the changelog entry will
say which versions are affected and what users should upgrade to.

## Hardening guidance for applications

- Treat `inner_html` and `style_node` like `innerHTML`: only pass markup
  and CSS you authored or sanitised with a dedicated sanitiser.
- Validate and encode data at the boundary where it enters the app (URL
  parameters, storage, network responses), not at every render.
- Serve the built `dist/` output with a production static host and a
  Content Security Policy appropriate for WebAssembly; the dev server is
  for local use only.
- Keep `wasm-bindgen` CLI and crate versions in agreement, and update
  dependencies promptly — the WASM boundary is part of your attack
  surface.
- Do not put secrets in `public/`, `rediv.toml`, or client-side state;
  anything shipped to the browser is public.

## Dependency security

Rediv's runtime builds on `wasm-bindgen`, `web-sys`, `js-sys` and related
crates, and the desktop side on Tauri. If you find a vulnerability in one
of those, report it to that project first. If Rediv's use of a dependency
is what makes it exploitable — an unsafe wrapper, a dangerous default, a
missing validation — that part is in scope here, so report it privately as
described above.
