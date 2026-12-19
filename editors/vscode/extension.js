const vscode = require("vscode");

const tags = [
  "a",
  "button",
  "div",
  "form",
  "h1",
  "h2",
  "header",
  "input",
  "label",
  "li",
  "main",
  "nav",
  "ol",
  "option",
  "p",
  "section",
  "select",
  "span",
  "textarea",
  "ul",
];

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
                  closingTag ? tag : `${tag}>$0</${tag}>`,
                );
                item.detail = "HTML element";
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
            ["el", "el(\"${1:div}\")"],
            ["text", "text(${1:value})"],
          ].map(([label, insertion]) => {
            const item = new vscode.CompletionItem(
              label,
              vscode.CompletionItemKind.Function,
            );
            item.insertText = new vscode.SnippetString(insertion);
            item.detail = "Rediv runtime API";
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
