const vscode = require("vscode");

const tags = [
  "a", "article", "aside", "audio", "blockquote", "br", "button", "canvas",
  "code", "details", "div", "em", "fieldset", "figcaption", "figure",
  "footer", "form", "h1", "h2", "h3", "h4", "h5", "h6", "header", "hr",
  "img", "input", "label", "legend", "li", "main", "nav", "ol", "option",
  "output", "p", "pre", "progress", "section", "select", "small", "span",
  "strong", "summary", "table", "tbody", "td", "textarea", "th", "thead",
  "tr", "ul", "video",
];

const voidTags = new Set(["br", "hr", "img", "input"]);

const tagDocs = {
  button: "Clickable button. Use `type=\"button\"` outside forms and `onclick={move |_| ...}` for handlers.",
  form: "Form element. Handle submission with `onsubmit={move |event| ...}`.",
  input: "Void input element. Two-way bind it with `bind:value={state}` or `bind:checked={state}`.",
  output: "Live result region; pair with `aria-live=\"polite\"` for announcements.",
};

const helperDocs = {
  use_state: "`use_state(|| initial)` — component state; clone it into event handlers, read with `.get()`, write with `.set(..)` / `.update(..)`.",
  use_effect: "`use_effect(|| { ... })` — run a side effect after render.",
  use_ref: "`use_ref(value)` — mutable reference that persists between renders.",
  use_future: "`use_future(|| async { ... })` — load asynchronous data.",
  use_context: "`use_context::<T>()` — read a value provided by an ancestor.",
  provide_context: "`provide_context(value)` — provide a value to descendant components.",
  el: "`el(\"div\")` — builder API element without a template.",
  text: "`text(value)` — builder API text node.",
  fragment: "`fragment(children)` — group children without a wrapper element.",
  keyed: "`keyed(key, node)` — stable identity for list items.",
};

const attributes = [
  ["aria-label", "aria-label=\"$0\""],
  ["aria-live", "aria-live=\"$0\""],
  ["bind:checked", "bind:checked={$0}"],
  ["bind:value", "bind:value={$0}"],
  ["class", "class=\"$0\""],
  ["disabled", "disabled"],
  ["href", "href=\"$0\""],
  ["id", "id=\"$0\""],
  ["onclick", "onclick={move |event| $0}"],
  ["onchange", "onchange={move |event| $0}"],
  ["oninput", "oninput={move |event| $0}"],
  ["onsubmit", "onsubmit={move |event| $0}"],
  ["role", "role=\"$0\""],
  ["src", "src=\"$0\""],
  ["style", "style=\"$0\""],
  ["type", "type=\"$0\""],
  ["value", "value=\"{$0}\""],
  ["alt", "alt=\"$0\""],
  ["for", "for=\"$0\""],
  ["key", "key={$0}"],
  ["name", "name=\"$0\""],
  ["placeholder", "placeholder=\"$0\""],
  ["ref", "ref={$0}"],
  ["title", "title=\"$0\""],
  ["checked", "checked={$0}"],
  ["required", "required"],
  ["onkeydown", "onkeydown={move |event| $0}"],
  ["onfocus", "onfocus={move |event| $0}"],
  ["onblur", "onblur={move |event| $0}"],
];

function activate(context) {
  const provider = vscode.languages.registerCompletionItemProvider(
    { language: "rsx" },
    {
      provideCompletionItems(document, position) {
        const prefix = document.getText(
          new vscode.Range(new vscode.Position(0, 0), position),
        );
        const open = prefix.lastIndexOf("<");
        const close = prefix.lastIndexOf(">");
        if (open > close && !insideRustExpression(prefix)) {
          const tagPrefix = prefix.slice(open + 1);
          if (/^\/?[A-Za-z][\w:-]*$/.test(tagPrefix) || /^\/?$/.test(tagPrefix)) {
            const closingTag = tagPrefix.startsWith("/");
            const typed = tagPrefix.replace(/^\//, "");
            const range = new vscode.Range(
              position.translate(0, -typed.length),
              position,
            );
            return tags
              .filter((tag) => tag.startsWith(typed))
              .map((tag) => {
                const item = new vscode.CompletionItem(
                  tag,
                  vscode.CompletionItemKind.Class,
                );
                item.range = range;
                item.insertText = new vscode.SnippetString(
                  closingTag ? tag : voidTags.has(tag) ? `${tag} $0/>` : `${tag}>$0</${tag}>`,
                );
                item.detail = voidTags.has(tag) ? "Void HTML element" : "HTML element";
                if (tagDocs[tag]) item.documentation = new vscode.MarkdownString(tagDocs[tag]);
                return item;
              });
          }

          if (/^\/?[A-Za-z][\w:-]*\s/.test(tagPrefix)) {
            const tagName = tagPrefix.match(/^\/?[A-Za-z][\w:-]*/)?.[0] ?? "";
            if (insideAttributeValue(tagPrefix.slice(tagName.length))) {
              return undefined;
            }
            const attributePrefix = tagPrefix.match(/[\w:-]*$/)?.[0] ?? "";
            const range = new vscode.Range(
              position.translate(0, -attributePrefix.length),
              position,
            );
            return attributes
              .filter(([name]) => name.startsWith(attributePrefix))
              .map(([name, insertion]) => {
                const item = new vscode.CompletionItem(
                  name,
                  name.startsWith("on")
                    ? vscode.CompletionItemKind.Event
                    : vscode.CompletionItemKind.Property,
                );
                item.range = range;
                item.insertText = new vscode.SnippetString(insertion);
                item.detail = "RSX attribute";
                return item;
              });
          }
        }

        const line = document.lineAt(position.line).text.slice(0, position.character);
        if (/\{\s*[\w]*$/.test(line)) {
          return [
            ["use_state", "use_state(|| ${1:initial_value})"],
            ["use_effect", "use_effect(|| { ${1} });"],
            ["use_ref", "use_ref(${1:value})"],
            ["use_future", "use_future(|| async { ${1} })"],
            ["use_context", "use_context::<${1:Type}>()"],
            ["provide_context", "provide_context(${1:value})"],
            ["el", "el(\"${1:div}\")"],
            ["text", "text(${1:value})"],
            ["fragment", "fragment(${1:children})"],
            ["keyed", "keyed(${1:key}, ${2:node})"],
          ].map(([label, insertion]) => {
            const item = new vscode.CompletionItem(
              label,
              vscode.CompletionItemKind.Function,
            );
            item.insertText = new vscode.SnippetString(insertion);
            item.detail = "Rediv runtime API";
            if (helperDocs[label]) {
              item.documentation = new vscode.MarkdownString(helperDocs[label]);
            }
            return item;
          });
        }

        return undefined;
      },
    },
    "<",
    " ",
    "{",
  );
  context.subscriptions.push(provider);

  const hover = vscode.languages.registerHoverProvider(
    { language: "rsx" },
    {
      provideHover(document, position) {
        const range = document.getWordRangeAtPosition(position, /[A-Za-z_][\w:-]*/);
        if (!range) return undefined;
        const word = document.getText(range);
        const doc = helperDocs[word] || tagDocs[word];
        if (!doc) return undefined;
        return new vscode.Hover(new vscode.MarkdownString(doc), range);
      },
    },
  );
  context.subscriptions.push(hover);

  context.subscriptions.push(
    vscode.commands.registerCommand("rediv.insertComponent", async () => {
      const editor = vscode.window.activeTextEditor;
      if (!editor) return;
      const snippet = new vscode.SnippetString(
        "#[component]\npub fn ${1:ComponentName}() -> Element {\n    ${0:<div></div>}\n}\n",
      );
      await editor.insertSnippet(snippet);
    }),
    vscode.commands.registerCommand("rediv.openReadme", async () => {
      const uri = vscode.Uri.joinPath(context.extensionUri, "README.md");
      const doc = await vscode.workspace.openTextDocument(uri);
      await vscode.window.showTextDocument(doc, { preview: true });
    }),
  );
}

function insideAttributeValue(text) {
  let quote = null;
  let braceDepth = 0;
  let escaped = false;
  for (const character of text) {
    if (quote) {
      if (escaped) {
        escaped = false;
      } else if (character === "\\") {
        escaped = true;
      } else if (character === quote) {
        quote = null;
      }
    } else if (character === "\"" || character === "'") {
      quote = character;
    } else if (character === "{") {
      braceDepth += 1;
    } else if (character === "}") {
      braceDepth = Math.max(0, braceDepth - 1);
    }
  }
  return quote !== null || braceDepth > 0;
}

function insideRustExpression(text) {
  let depth = 0;
  let quote = null;
  let escaped = false;
  for (const character of text) {
    if (quote) {
      if (escaped) {
        escaped = false;
      } else if (character === "\\") {
        escaped = true;
      } else if (character === quote) {
        quote = null;
      }
    } else if (character === "\"" || character === "'") {
      quote = character;
    } else if (character === "{") {
      depth += 1;
    } else if (character === "}") {
      depth = Math.max(0, depth - 1);
    }
  }
  return depth > 0;
}

function deactivate() {}

module.exports = { activate, deactivate };
