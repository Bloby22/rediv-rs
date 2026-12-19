# Security Policy

## Supported versions

rediv-rs is in early development. Only the latest release receives security
fixes.

| Version | Supported |
|---------|-----------|
| 0.1.x   | ✅        |
| < 0.1   | ❌        |

## Reporting a vulnerability

Please report security issues **privately** to the repository owner through
GitHub instead of opening a public issue, so the problem can be fixed before
it is publicly known.

A useful report includes:

- A description of the vulnerability and its impact.
- Steps or a minimal example that reproduces it.
- The affected version, feature flags and target (native or WASM).
- Any suggested fix, if you have one.

You can expect an acknowledgement as soon as the maintainer sees the report.
Please give the project a reasonable amount of time to publish a fix before
disclosing the issue publicly.

## Scope

In scope: the compiler, runtime, CLI and editor extension sources in this
repository. Out of scope: vulnerabilities in third-party dependencies (report
those upstream), and issues that require already-compromised local access.
