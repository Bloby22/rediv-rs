# <img src="https://raw.githubusercontent.com/rediv-rs/rediv-rs/main/editors/vscode/icon.png" alt="Rediv orange Rust-style tools icon" width="32" height="32"> Rediv RSX for VS Code

Editor support for [rediv-rs](https://github.com/rediv-rs/rediv-rs) `.rsx` files: Rust components
with JSX-like templates.

## Features

- **Syntax highlighting** for `.rsx` files: Rust code (keywords, types,
  macros, lifetimes, raw strings, doc comments, format placeholders),
  markup (components vs. HTML tags, fragments, spread attributes, boolean
  attributes, `on*`/`bind:`/`aria-`/`data-` attributes), HTML entities and
  embedded CSS inside `style="..."`.
- **IntelliSense completions**
  - all HTML elements with documentation; void elements self-close and
    closing tags suggest the innermost open tag first;
  - your own components, discovered from `#[component]` functions in the
    current file and across the workspace, with props pre-filled;
  - attributes filtered per element (plus global, ARIA, `data-*`, event
    handlers and `bind:`), skipping attributes already present;
  - enumerated attribute values (`type`, `method`, `target`, `role`,
    `aria-live`, `loading`, `autocomplete`, …);
  - Rediv runtime helpers with real signatures, Rust keywords, types and
    macros inside `{...}` expressions, and `State` methods after a dot.
- **Hover documentation** for elements, attributes, events, ARIA, runtime
  helpers (with signatures) and your components.
- **Signature help** for runtime helpers while typing arguments.
- **Go to definition** (F12) for components, across workspace files.
- **Outline** of components, functions, structs, enums and traits, plus
  **folding** for nested tags.
- **Diagnostics** for mismatched, unclosed and void closing tags, duplicate
  attributes and string event handlers — with a quick fix that renames a
  mismatched closing tag.
- **Snippets** (30) for components, hooks, forms, tables, lists, dialogs
  and more.
- **Commands**: *Rediv: Insert Component Skeleton*, *Rediv: Wrap Selection
  in Tag* (`Ctrl+Shift+W` / `Cmd+Shift+W`) and *Rediv: Open Extension
  README*.
- **Language configuration**: bracket matching, auto-closing pairs,
  indentation, folding markers and comment toggling for `.rsx` files.

## Requirements

- Visual Studio Code 1.85 or newer.

## Install from a .vsix package

The extension is not published to the Marketplace yet. Build the package
and install it:

```powershell
cd editors/vscode
npm install
npx --yes @vscode/vsce package
code --install-extension rediv-rsx-0.3.0.vsix
```

`vsce` is not a global command unless you install it; `npx` runs it
without a global install. You can also install the `.vsix` from the
Extensions view via **… → Install from VSIX…**.

## Try it locally

Or run it from source:

1. Open this folder (`editors/vscode`) in VS Code.
2. Press **F5** to launch an Extension Development Host.
3. In the new window, open an `.rsx` file — for example
   [`examples/counter/src/main.rsx`](https://github.com/rediv-rs/rediv-rs/blob/main/examples/counter/src/main.rsx).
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

Licensed under either of [MIT](https://github.com/rediv-rs/rediv-rs/blob/main/LICENSE-MIT) or
[Apache-2.0](https://github.com/rediv-rs/rediv-rs/blob/main/LICENSE-APACHE), at your option — the same terms as
rediv-rs itself.
