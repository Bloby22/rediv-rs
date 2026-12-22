# Changelog

All notable changes to the Rediv RSX VS Code extension are documented here.

## 0.3.3

- Recognise `<script>` (and `<style>`) as raw-text elements: the
  JavaScript body is highlighted as JavaScript and diagnostics,
  folding and the open-tag stack skip it, so `<`, braces and
  tag-looking strings inside a script are no longer reported as
  unclosed tags. An unclosed `<script>` still reports.

## 0.3.2

- Fix `->` handling. `<>` is no longer a bracket pair in the language
  configuration, so the `>` of every arrow (and of generics and
  comparisons) is not painted as an unmatched closing bracket, and a
  line ending in `-> Vec<Element>` no longer counts as an opening tag
  for indentation. Tag scanning (diagnostics, folding, the open-tag
  stack and completion context) now respects braced attribute
  expressions and strings, so an arrow in a render prop
  (`render={|props| -> Element { ... }}`), a comparison or a generic
  inside `{...}` no longer ends the tag early and reports the real
  closing tag as unmatched. Real unclosed tags are still reported.

## 0.3.1

- Fix false "Tag <Element> is never closed" diagnostics on Rust generics
  such as `Vec<Element>`: tag scanning (diagnostics, folding and the
  open-tag stack behind closing-tag completion) now tells markup apart
  from generic argument lists (`HashMap<String, Element>`,
  `collect::<Vec<Element>>()`, `fn render<T: Clone>()`), comparisons and
  associated types, while real unclosed/mismatched tags are still
  reported. The grammar no longer highlights a generic argument glued to
  a type name as a tag either.

## 0.3.0

- IntelliSense: all HTML elements with documentation, void-element
  handling, innermost-tag closing suggestions and fragment completion.
- Component completions discovered from `#[component]` functions in the
  current file and across the workspace, with props pre-filled.
- Attribute completions filtered per element, plus global, ARIA, `data-*`,
  event-handler and `bind:` attributes; attributes already present are
  skipped.
- Enumerated attribute-value completions (`type`, `method`, `target`,
  `role`, `aria-live`, `loading`, `autocomplete`, and more).
- Runtime-helper, Rust keyword, type and macro completions inside
  expressions, `State` method completions after a dot, hover signatures
  and signature help — with signatures corrected to the real runtime API.
- Go to definition for components, document outline, tag folding,
  diagnostics for mismatched/unclosed/void/duplicate markup with a
  closing-tag quick fix, and a Wrap Selection in Tag command.
- Grammar: doc comments, raw/byte strings, char literals, lifetimes,
  macros, attributes, paths, properties, closure parameters, format
  placeholders, HTML entities, fragments, spread/boolean attributes,
  `aria-`/`data-` highlighting and embedded CSS in `style="..."`.
- 14 new snippets (table, select, nav, card, match, async state,
  checkbox, image, details, dialog, router link, empty-state list,
  mount, effect fetch); 30 snippets in total.

## 0.2.0

- New orange hammer-and-wrench icon.
- Hover documentation for HTML tags, RSX attributes, and runtime helpers.
- More tag and attribute completions, including void elements that no
  longer insert a closing tag.
- Commands to insert a component skeleton and open the extension README.
- More snippets: effects, refs, futures, context, conditionals, keyed
  lists, fragments, bound forms, props, and a counter.
- Grammar now highlights Rust keywords, numbers, constants, runtime
  helpers, and capitalized component names.
- Language configuration gained indentation, folding, and tag-pair rules.
- Packaging support: `.vscodeignore`, `LICENSE`, and an npm `package`
  script using `@vscode/vsce`.

## 0.1.0

- Initial release: syntax highlighting, snippets, completions, and
  language configuration for `.rsx` files.
