# <img src="icon.png" alt="Rediv orange Rust-style tools icon" width="32" height="32"> Rediv RSX for VS Code

Editor support for [rediv-rs](../../README.md) `.rsx` files: Rust components
with JSX-like templates.

## Features

- **Syntax highlighting** for `.rsx` files (Rust code and markup).
- **Snippets** for common RSX patterns.
- **Completions** for HTML tags (void elements included), RSX attributes,
  event handlers and runtime helpers — type `<`, a space inside an opening
  tag, or `{` to trigger them.
- **Hover documentation** for tags and runtime helpers such as
  `use_state`, `use_effect` and `bind:value` inputs.
- **Commands**: *Rediv: Insert Component Skeleton* (also in the editor
  context menu) and *Rediv: Open Extension README*.
- **Language configuration**: bracket matching, auto-closing pairs and
  comment toggling for `.rsx` files.

## Requirements

- Visual Studio Code 1.85 or newer.

## Install from a .vsix package

The extension is not published to the Marketplace yet. Build the package
and install it:

```powershell
cd editors/vscode
npm install
npx --yes @vscode/vsce package
code --install-extension rediv-rsx-0.2.0.vsix
```

`vsce` is not a global command unless you install it; `npx` runs it
without a global install. You can also install the `.vsix` from the
Extensions view via **… → Install from VSIX…**.

## Try it locally

Or run it from source:

1. Open this folder (`editors/vscode`) in VS Code.
2. Press **F5** to launch an Extension Development Host.
3. In the new window, open an `.rsx` file — for example
   [`examples/counter/src/main.rsx`](../../examples/counter/src/main.rsx).
4. Type `<`, a space inside an opening tag, or `{` to see completions.

## What's in this folder

| File                              | Purpose                                  |
|-----------------------------------|------------------------------------------|
| `package.json`                    | Extension manifest                       |
| `extension.js`                    | Completion provider                      |
| `language-configuration.json`     | Brackets, comments and word rules        |
| `syntaxes/rsx.tmLanguage.json`    | TextMate grammar for highlighting        |
| `snippets/rsx.json`               | RSX snippets                             |
| `icon.png`                        | Orange Rust-style tools icon (128×128)   |
| `CHANGELOG.md`                    | Extension changelog                      |
| `.vscodeignore`                   | Files excluded from the .vsix package    |
| `favicon.svg`                     | Source artwork for the icon              |

## License

Licensed under either of [MIT](../../LICENSE-MIT) or
[Apache-2.0](../../LICENSE-APACHE), at your option — the same terms as
rediv-rs itself.
