const vscode = require("vscode");

// ---------------------------------------------------------------------------
// Data: HTML elements, attributes, events, ARIA and the Rediv runtime API.
// ---------------------------------------------------------------------------

const tagDocs = {
  a: "Hyperlink. Use `href` for the target and `rel=\"noopener\"` with `target=\"_blank\"`.",
  abbr: "Abbreviation; put the expansion in `title`.",
  address: "Contact information for the nearest article or page.",
  area: "Void clickable region inside an image map.",
  article: "Self-contained composition, e.g. a blog post or card.",
  aside: "Content tangentially related to the surrounding content.",
  audio: "Audio player; add `controls` and a `src` or `<source>` children.",
  b: "Text to draw attention to without extra importance.",
  base: "Void base URL for relative links; belongs in `<head>`.",
  bdi: "Isolates text direction from its surroundings.",
  bdo: "Overrides text direction; set `dir`.",
  blockquote: "Extended quotation; cite the source in `cite`.",
  body: "Document body.",
  br: "Void line break.",
  button: "Clickable button. Use `type=\"button\"` outside forms and `onclick={move |_| ...}` for handlers.",
  canvas: "Bitmap drawing surface; size it with `width`/`height` and draw via a ref.",
  caption: "Title of a `<table>`; must be its first child.",
  cite: "Title of a creative work being referenced.",
  code: "Inline code fragment.",
  col: "Void column definition inside `<colgroup>`.",
  colgroup: "Group of table columns.",
  data: "Machine-readable value in `value` with human-readable text inside.",
  datalist: "Suggested values for an `<input list=\"...\">`.",
  dd: "Description/details for a `<dt>` term.",
  del: "Deleted text; `cite` and `datetime` explain the change.",
  details: "Disclosure widget; first child is `<summary>`, toggle with `open`.",
  dfn: "Term being defined.",
  dialog: "Modal or non-modal dialog; open it with the `open` attribute or `showModal()`.",
  div: "Generic block container with no semantics of its own.",
  dl: "Description list of `<dt>`/`<dd>` pairs.",
  dt: "Term in a description list.",
  em: "Stressed emphasis.",
  embed: "Void embedded external content.",
  fieldset: "Group of related form controls; label it with `<legend>`.",
  figcaption: "Caption for a `<figure>`.",
  figure: "Self-contained media with an optional `<figcaption>`.",
  footer: "Footer for a section or page.",
  form: "Form element. Handle submission with `onsubmit={move |event| ...}`.",
  h1: "Top-level heading; one per page or section.",
  h2: "Second-level heading.",
  h3: "Third-level heading.",
  h4: "Fourth-level heading.",
  h5: "Fifth-level heading.",
  h6: "Sixth-level heading.",
  head: "Document metadata container.",
  header: "Introductory content or navigation for a section.",
  hgroup: "Heading with related subheading content.",
  hr: "Void thematic break between paragraphs.",
  html: "Root element; set `lang`.",
  i: "Alternate voice or mood, e.g. a technical term.",
  iframe: "Nested browsing context; always give it a `title` for accessibility.",
  img: "Void image. Always set `alt` (empty for decorative images) and `src`.",
  input: "Void input element. Two-way bind it with `bind:value={state}` or `bind:checked={state}`.",
  ins: "Inserted text; `cite` and `datetime` explain the change.",
  kbd: "Keyboard input.",
  label: "Caption for a form control; link it with `for` matching the control `id`.",
  legend: "Caption for a `<fieldset>`; must be its first child.",
  li: "List item inside `<ul>`, `<ol>` or `<menu>`.",
  link: "Void relationship to an external resource, e.g. a stylesheet.",
  main: "Dominant content of the document; one visible `<main>` per page.",
  map: "Image map; referenced by `usemap` on `<img>`.",
  mark: "Highlighted text relevant in the current context.",
  menu: "List of commands or menu items.",
  meta: "Void metadata such as charset or viewport.",
  meter: "Scalar measurement within a known range (`min`/`max`/`value`).",
  nav: "Section with navigation links.",
  noscript: "Fallback content when scripting is unavailable.",
  object: "Embedded external resource with fallback content inside.",
  ol: "Ordered list; control numbering with `start`, `reversed` and `type`.",
  optgroup: "Group of `<option>` elements with a `label`.",
  option: "Choice inside `<select>` or `<datalist>`; set `value` and `selected`.",
  output: "Live result region; pair with `aria-live=\"polite\"` for announcements.",
  p: "Paragraph.",
  picture: "Responsive image with `<source>` variants and an `<img>` fallback.",
  pre: "Preformatted text; whitespace is preserved.",
  progress: "Task completion progress (`value` of `max`).",
  q: "Short inline quotation.",
  rp: "Fallback parentheses for ruby annotations.",
  rt: "Ruby annotation text (pronunciation).",
  ruby: "Ruby annotation for East Asian typography.",
  s: "Text that is no longer correct or relevant.",
  samp: "Sample output from a program.",
  script: "Executable script or data block.",
  search: "Section containing search controls.",
  section: "Thematic grouping of content, usually with a heading.",
  select: "Drop-down choice control; bind it with `bind:value={state}`.",
  slot: "Placeholder inside a web component template.",
  small: "Side comments and small print.",
  source: "Void media source for `<picture>`, `<audio>` or `<video>`.",
  span: "Generic inline container with no semantics of its own.",
  strong: "Strong importance, seriousness or urgency.",
  style: "CSS style information for the document.",
  sub: "Subscript text.",
  summary: "Visible heading for a `<details>` disclosure widget.",
  sup: "Superscript text.",
  table: "Tabular data with rows and cells.",
  tbody: "Group of table body rows.",
  td: "Table data cell; span with `colspan`/`rowspan`.",
  template: "Inert HTML template cloned by script.",
  textarea: "Multi-line text input; bind it with `bind:value={state}`.",
  tfoot: "Group of table footer rows.",
  th: "Table header cell; set `scope` to `col` or `row`.",
  thead: "Group of table header rows.",
  time: "Date or time; machine-readable value in `datetime`.",
  title: "Document title shown in the browser tab.",
  tr: "Table row of `<th>`/`<td>` cells.",
  track: "Void timed text track (subtitles/captions) for media elements.",
  u: "Unarticulated annotation, e.g. a spelling mark.",
  ul: "Unordered list.",
  var: "Variable in a mathematical expression or program.",
  video: "Video player; add `controls`, `poster` and `<source>`/`<track>` children.",
  wbr: "Void optional line-break opportunity.",
};

const tags = Object.keys(tagDocs);
const voidTags = new Set([
  "area", "base", "br", "col", "embed", "hr", "img", "input", "link",
  "meta", "source", "track", "wbr",
]);

const events = [
  "onclick", "ondblclick", "onmousedown", "onmouseup", "onmousemove",
  "onmouseover", "onmouseout", "onmouseenter", "onmouseleave", "oncontextmenu",
  "onkeydown", "onkeyup", "onkeypress", "oninput", "onchange", "onsubmit",
  "onreset", "onfocus", "onblur", "onfocusin", "onfocusout", "onscroll",
  "onwheel", "ontouchstart", "ontouchmove", "ontouchend", "onpointerdown",
  "onpointerup", "onpointermove", "onpointerenter", "onpointerleave",
  "ondrag", "ondragstart", "ondragend", "ondragover", "ondragenter",
  "ondragleave", "ondrop", "oncopy", "oncut", "onpaste", "onload", "onerror",
  "onplay", "onpause", "onended", "ontimeupdate", "onvolumechange",
  "onanimationstart", "onanimationend", "ontransitionend", "ontoggle",
  "oninvalid", "onsearch", "onselect",
];

const ariaAttributes = [
  "aria-label", "aria-labelledby", "aria-describedby", "aria-hidden",
  "aria-live", "aria-atomic", "aria-busy", "aria-controls", "aria-current",
  "aria-disabled", "aria-expanded", "aria-haspopup", "aria-invalid",
  "aria-pressed", "aria-readonly", "aria-required", "aria-selected",
  "aria-checked", "aria-orientation", "aria-valuemin", "aria-valuemax",
  "aria-valuenow", "aria-valuetext", "aria-posinset", "aria-setsize",
  "aria-level", "aria-multiline", "aria-multiselectable", "aria-placeholder",
  "aria-roledescription", "aria-keyshortcuts", "aria-details", "aria-errormessage",
  "aria-flowto", "aria-owns", "aria-relevant",
];

const globalAttributes = [
  ["class", "class=\"$0\"", "CSS class list"],
  ["id", "id=\"$0\"", "Unique element id"],
  ["style", "style=\"$0\"", "Inline CSS declarations"],
  ["title", "title=\"$0\"", "Advisory tooltip text"],
  ["lang", "lang=\"$0\"", "Language of the element content"],
  ["dir", "dir=\"$0\"", "Text direction: ltr, rtl or auto"],
  ["hidden", "hidden", "Hide the element"],
  ["tabindex", "tabindex=\"$0\"", "Keyboard focus order"],
  ["role", "role=\"$0\"", "ARIA role"],
  ["draggable", "draggable=\"$0\"", "Whether the element can be dragged"],
  ["contenteditable", "contenteditable=\"$0\"", "Make the content editable"],
  ["spellcheck", "spellcheck=\"$0\"", "Enable spell checking"],
  ["translate", "translate=\"$0\"", "Whether to translate the content"],
  ["accesskey", "accesskey=\"$0\"", "Keyboard shortcut hint"],
  ["data-", "data-${1:name}=\"$0\"", "Custom data attribute"],
  ["key", "key={$0}", "Stable identity for list items"],
  ["ref", "ref={$0}", "Reference to the rendered node"],
  ["bind:value", "bind:value={$0}", "Two-way bind the value to state"],
  ["bind:checked", "bind:checked={$0}", "Two-way bind checked state"],
];

// Attributes that only make sense on specific elements.
const tagAttributes = {
  a: [["href", "href=\"$0\""], ["target", "target=\"$0\""], ["rel", "rel=\"$0\""], ["download", "download"], ["hreflang", "hreflang=\"$0\""], ["ping", "ping=\"$0\""], ["referrerpolicy", "referrerpolicy=\"$0\""]],
  img: [["src", "src=\"$0\""], ["alt", "alt=\"$0\""], ["width", "width=\"$0\""], ["height", "height=\"$0\""], ["loading", "loading=\"$0\""], ["decoding", "decoding=\"$0\""], ["srcset", "srcset=\"$0\""], ["sizes", "sizes=\"$0\""], ["usemap", "usemap=\"$0\""], ["referrerpolicy", "referrerpolicy=\"$0\""]],
  input: [["type", "type=\"$0\""], ["name", "name=\"$0\""], ["value", "value=\"{$0}\""], ["placeholder", "placeholder=\"$0\""], ["checked", "checked={$0}"], ["disabled", "disabled"], ["readonly", "readonly"], ["required", "required"], ["min", "min=\"$0\""], ["max", "max=\"$0\""], ["step", "step=\"$0\""], ["minlength", "minlength=\"$0\""], ["maxlength", "maxlength=\"$0\""], ["pattern", "pattern=\"$0\""], ["autocomplete", "autocomplete=\"$0\""], ["autofocus", "autofocus"], ["multiple", "multiple"], ["accept", "accept=\"$0\""], ["list", "list=\"$0\""], ["inputmode", "inputmode=\"$0\""], ["size", "size=\"$0\""]],
  button: [["type", "type=\"$0\""], ["disabled", "disabled"], ["name", "name=\"$0\""], ["value", "value=\"$0\""], ["autofocus", "autofocus"], ["formaction", "formaction=\"$0\""]],
  form: [["action", "action=\"$0\""], ["method", "method=\"$0\""], ["enctype", "enctype=\"$0\""], ["target", "target=\"$0\""], ["autocomplete", "autocomplete=\"$0\""], ["novalidate", "novalidate"], ["name", "name=\"$0\""]],
  label: [["for", "for=\"$0\""]],
  select: [["name", "name=\"$0\""], ["multiple", "multiple"], ["disabled", "disabled"], ["required", "required"], ["size", "size=\"$0\""], ["autocomplete", "autocomplete=\"$0\""], ["autofocus", "autofocus"]],
  option: [["value", "value=\"$0\""], ["selected", "selected"], ["disabled", "disabled"], ["label", "label=\"$0\""]],
  optgroup: [["label", "label=\"$0\""], ["disabled", "disabled"]],
  textarea: [["name", "name=\"$0\""], ["rows", "rows=\"$0\""], ["cols", "cols=\"$0\""], ["placeholder", "placeholder=\"$0\""], ["disabled", "disabled"], ["readonly", "readonly"], ["required", "required"], ["maxlength", "maxlength=\"$0\""], ["wrap", "wrap=\"$0\""], ["autocomplete", "autocomplete=\"$0\""], ["autofocus", "autofocus"]],
  video: [["src", "src=\"$0\""], ["controls", "controls"], ["autoplay", "autoplay"], ["loop", "loop"], ["muted", "muted"], ["poster", "poster=\"$0\""], ["width", "width=\"$0\""], ["height", "height=\"$0\""], ["preload", "preload=\"$0\""], ["playsinline", "playsinline"]],
  audio: [["src", "src=\"$0\""], ["controls", "controls"], ["autoplay", "autoplay"], ["loop", "loop"], ["muted", "muted"], ["preload", "preload=\"$0\""]],
  source: [["src", "src=\"$0\""], ["srcset", "srcset=\"$0\""], ["sizes", "sizes=\"$0\""], ["media", "media=\"$0\""], ["type", "type=\"$0\""]],
  track: [["src", "src=\"$0\""], ["kind", "kind=\"$0\""], ["srclang", "srclang=\"$0\""], ["label", "label=\"$0\""], ["default", "default"]],
  td: [["colspan", "colspan=\"$0\""], ["rowspan", "rowspan=\"$0\""], ["headers", "headers=\"$0\""]],
  th: [["colspan", "colspan=\"$0\""], ["rowspan", "rowspan=\"$0\""], ["scope", "scope=\"$0\""], ["abbr", "abbr=\"$0\""]],
  col: [["span", "span=\"$0\""]],
  colgroup: [["span", "span=\"$0\""]],
  details: [["open", "open"], ["name", "name=\"$0\""]],
  dialog: [["open", "open"]],
  progress: [["value", "value=\"{$0}\""], ["max", "max=\"$0\""]],
  meter: [["value", "value=\"{$0}\""], ["min", "min=\"$0\""], ["max", "max=\"$0\""], ["low", "low=\"$0\""], ["high", "high=\"$0\""], ["optimum", "optimum=\"$0\""]],
  ol: [["start", "start=\"$0\""], ["reversed", "reversed"], ["type", "type=\"$0\""]],
  li: [["value", "value=\"$0\""]],
  time: [["datetime", "datetime=\"$0\""]],
  data: [["value", "value=\"$0\""]],
  blockquote: [["cite", "cite=\"$0\""]],
  q: [["cite", "cite=\"$0\""]],
  del: [["cite", "cite=\"$0\""], ["datetime", "datetime=\"$0\""]],
  ins: [["cite", "cite=\"$0\""], ["datetime", "datetime=\"$0\""]],
  iframe: [["src", "src=\"$0\""], ["srcdoc", "srcdoc=\"$0\""], ["width", "width=\"$0\""], ["height", "height=\"$0\""], ["loading", "loading=\"$0\""], ["sandbox", "sandbox=\"$0\""], ["allow", "allow=\"$0\""], ["allowfullscreen", "allowfullscreen"], ["referrerpolicy", "referrerpolicy=\"$0\""], ["name", "name=\"$0\""]],
  canvas: [["width", "width=\"$0\""], ["height", "height=\"$0\""]],
  map: [["name", "name=\"$0\""]],
  area: [["shape", "shape=\"$0\""], ["coords", "coords=\"$0\""], ["href", "href=\"$0\""], ["alt", "alt=\"$0\""], ["target", "target=\"$0\""]],
  object: [["data", "data=\"$0\""], ["type", "type=\"$0\""], ["width", "width=\"$0\""], ["height", "height=\"$0\""]],
  embed: [["src", "src=\"$0\""], ["type", "type=\"$0\""], ["width", "width=\"$0\""], ["height", "height=\"$0\""]],
  link: [["rel", "rel=\"$0\""], ["href", "href=\"$0\""], ["type", "type=\"$0\""], ["media", "media=\"$0\""], ["sizes", "sizes=\"$0\""]],
  meta: [["charset", "charset=\"$0\""], ["name", "name=\"$0\""], ["content", "content=\"$0\""], ["http-equiv", "http-equiv=\"$0\""]],
  script: [["src", "src=\"$0\""], ["type", "type=\"$0\""], ["defer", "defer"], ["async", "async"], ["nomodule", "nomodule"]],
  fieldset: [["disabled", "disabled"], ["name", "name=\"$0\""]],
  output: [["for", "for=\"$0\""], ["name", "name=\"$0\""]],
  html: [["lang", "lang=\"$0\""]],
};

// Enumerated attribute values, keyed by tag then attribute ("" = any tag).
const attributeValues = {
  input: { type: ["text", "password", "email", "number", "checkbox", "radio", "submit", "reset", "button", "hidden", "date", "time", "datetime-local", "month", "week", "file", "range", "color", "search", "tel", "url", "image"] },
  button: { type: ["button", "submit", "reset"] },
  form: { method: ["get", "post", "dialog"], enctype: ["application/x-www-form-urlencoded", "multipart/form-data", "text/plain"], autocomplete: ["on", "off"] },
  a: { target: ["_self", "_blank", "_parent", "_top"], rel: ["noopener", "noreferrer", "nofollow", "external", "help", "license", "next", "prev", "search", "tag"] },
  img: { loading: ["lazy", "eager"], decoding: ["async", "sync", "auto"] },
  iframe: { loading: ["lazy", "eager"] },
  video: { preload: ["none", "metadata", "auto"] },
  audio: { preload: ["none", "metadata", "auto"] },
  track: { kind: ["subtitles", "captions", "descriptions", "chapters", "metadata"] },
  th: { scope: ["col", "row", "colgroup", "rowgroup"] },
  ol: { type: ["1", "a", "A", "i", "I"] },
  area: { shape: ["rect", "circle", "poly", "default"] },
  textarea: { wrap: ["soft", "hard", "off"] },
  script: { type: ["module", "text/javascript", "application/json"] },
  "": {
    dir: ["ltr", "rtl", "auto"],
    draggable: ["true", "false"],
    contenteditable: ["true", "false", "plaintext-only"],
    spellcheck: ["true", "false"],
    translate: ["yes", "no"],
    "aria-live": ["polite", "assertive", "off"],
    "aria-hidden": ["true", "false"],
    "aria-expanded": ["true", "false"],
    "aria-pressed": ["true", "false", "mixed"],
    "aria-checked": ["true", "false", "mixed"],
    "aria-current": ["page", "step", "location", "date", "time", "true", "false"],
    "aria-haspopup": ["true", "false", "menu", "listbox", "tree", "grid", "dialog"],
    "aria-invalid": ["true", "false", "grammar", "spelling"],
    "aria-orientation": ["horizontal", "vertical"],
    role: ["button", "link", "navigation", "main", "banner", "contentinfo", "complementary", "search", "form", "dialog", "alertdialog", "alert", "status", "log", "tab", "tablist", "tabpanel", "menu", "menuitem", "listbox", "option", "checkbox", "radio", "switch", "slider", "progressbar", "tooltip", "img", "presentation", "none", "heading", "list", "listitem", "table", "row", "cell", "columnheader", "rowheader", "grid", "tree", "treeitem", "toolbar", "separator", "group", "region", "article", "document", "application"],
    inputmode: ["none", "text", "decimal", "numeric", "tel", "search", "email", "url"],
    autocomplete: ["on", "off", "name", "email", "username", "current-password", "new-password", "one-time-code", "tel", "url", "street-address", "postal-code", "country", "bday"],
    referrerpolicy: ["no-referrer", "origin", "same-origin", "strict-origin", "strict-origin-when-cross-origin", "unsafe-url"],
  },
};

const helpers = {
  use_state: {
    signature: "use_state(init: impl FnOnce() -> T) -> State<T>",
    params: ["init"],
    doc: "Component state. Clone it into event handlers, read with `.get()`, write with `.set(..)` / `.update(..)`. Hooks must run in the same order on every render.",
    snippet: "use_state(|| ${1:initial_value})",
  },
  use_effect: {
    signature: "use_effect(effect: impl FnOnce())",
    params: ["effect"],
    doc: "Run a side effect after render.",
    snippet: "use_effect(|| {\n\t${1}\n});",
  },
  use_ref: {
    signature: "use_ref<T>(value: T) -> Rc<RefCell<T>>",
    params: ["value"],
    doc: "Mutable reference that persists between renders without triggering a re-render.",
    snippet: "use_ref(${1:value})",
  },
  use_future: {
    signature: "use_future(future: impl Future<Output = ()> + 'static)",
    params: ["future"],
    doc: "Spawn an async task (fire-and-forget); write results into state from inside the future.",
    snippet: "use_future(async move { ${1} });",
  },
  use_context: {
    signature: "use_context::<T: Clone>() -> Option<T>",
    params: [],
    doc: "Read a value provided by an ancestor with `provide_context`.",
    snippet: "use_context::<${1:Type}>()",
  },
  provide_context: {
    signature: "provide_context(value: T)",
    params: ["value"],
    doc: "Provide a value to descendant components.",
    snippet: "provide_context(${1:value})",
  },
  el: {
    signature: "el(tag: impl Into<String>) -> El",
    params: ["tag"],
    doc: "Builder API element without a template; chain `.class(..)`, `.attr(..)`, `.on(..)`, `.child(..)`.",
    snippet: "el(\"${1:div}\")",
  },
  text: {
    signature: "text(value: impl ToString) -> Node",
    params: ["value"],
    doc: "Builder API text node.",
    snippet: "text(${1:value})",
  },
  fragment: {
    signature: "fragment(children: impl IntoIterator<Item = impl IntoNode>) -> Node",
    params: ["children"],
    doc: "Group children without a wrapper element; in RSX use `<>...</>`.",
    snippet: "fragment(${1:children})",
  },
  keyed: {
    signature: "keyed(key: impl Into<String>, node: impl IntoNode) -> Node",
    params: ["key", "node"],
    doc: "Stable identity for list items so re-renders can match them up.",
    snippet: "keyed(${1:key}, ${2:node})",
  },
  mount: {
    signature: "mount(selector: &str, app: impl IntoNode) -> Result<(), JsValue>",
    params: ["selector", "app"],
    doc: "Mount a root element into the DOM node matching `selector`.",
    snippet: "mount(\"${1:#app}\", ${2:root})",
  },
  mount_component: {
    signature: "mount_component(selector: &str, render: impl Fn() -> Node) -> Result<MountedApp, JsValue>",
    params: ["selector", "render"],
    doc: "Mount a component function into the DOM node matching `selector`.",
    snippet: "mount_component(\"${1:#app}\", ${2:App})",
  },
  navigate: {
    signature: "navigate(path: &str) -> Result<(), JsValue>",
    params: ["path"],
    doc: "Navigate the router to `path` without a page reload.",
    snippet: "navigate(\"${1:/}\")",
  },
  current_path: {
    signature: "current_path() -> Result<String, JsValue>",
    params: [],
    doc: "Current router path.",
    snippet: "current_path()",
  },
  class_if: {
    signature: "class_if(class: impl Into<String>, enabled: bool) -> Self",
    params: ["class", "enabled"],
    doc: "Builder API: add a class only when `enabled` is true.",
    snippet: "class_if(${1:condition}, \"${2:class-name}\")",
  },
  bind_value: {
    signature: "bind_value(value: impl ToString, setter: impl FnMut(String))",
    params: ["value", "setter"],
    doc: "Builder API two-way value binding; in RSX use `bind:value={state}`.",
    snippet: "bind_value(${1:value}, ${2:setter})",
  },
  bind_checked: {
    signature: "bind_checked(checked: bool, setter: impl FnMut(bool))",
    params: ["checked", "setter"],
    doc: "Builder API two-way checked binding; in RSX use `bind:checked={state}`.",
    snippet: "bind_checked(${1:checked}, ${2:setter})",
  },
  node_ref: {
    signature: "node_ref() -> NodeRef",
    params: [],
    doc: "Reference to the rendered DOM node; attach it with `ref={...}`.",
    snippet: "node_ref()",
  },
  inner_html: {
    signature: "inner_html(html: impl Into<String>) -> Self",
    params: ["html"],
    doc: "Render raw HTML. Only pass trusted, sanitized markup.",
    snippet: "inner_html(${1:html})",
  },
};

const stateMethods = [
  ["get", "get()", "Read the current value."],
  ["set", "set(${1:value})", "Replace the value and re-render."],
  ["update", "update(|value| ${1:*value += 1})", "Mutate the value in place and re-render."],
  ["clone", "clone()", "Clone the handle, e.g. to move it into a handler."],
];

const rustKeywords = [
  ["let", "let ${1:name} = ${0};"],
  ["if", "if ${1:condition} {\n\t${0}\n}"],
  ["if let", "if let ${1:Some(value)} = ${2:option} {\n\t${0}\n}"],
  ["else", "else {\n\t${0}\n}"],
  ["match", "match ${1:value} {\n\t${2:_} => ${0},\n}"],
  ["for", "for ${1:item} in ${2:items} {\n\t${0}\n}"],
  ["while", "while ${1:condition} {\n\t${0}\n}"],
  ["loop", "loop {\n\t${0}\n}"],
  ["return", "return ${0};"],
  ["move", "move |${1:event}| ${0}"],
  ["async", "async { ${0} }"],
  ["await", "await"],
  ["fn", "fn ${1:name}(${2}) -> ${3:Element} {\n\t${0}\n}"],
  ["pub fn", "pub fn ${1:name}(${2}) -> ${3:Element} {\n\t${0}\n}"],
  ["struct", "struct ${1:Name} {\n\t${0}\n}"],
  ["enum", "enum ${1:Name} {\n\t${0}\n}"],
  ["impl", "impl ${1:Type} {\n\t${0}\n}"],
  ["use", "use ${1:rediv::prelude::*};"],
  ["const", "const ${1:NAME}: ${2:u32} = ${0};"],
];

const rustTypes = [
  "Element", "State", "Signal", "Store", "Memo", "Props", "Children",
  "String", "Vec", "Option", "Result", "Box", "bool", "u32", "u64",
  "usize", "i32", "i64", "f32", "f64", "str", "char",
];

const rustMacros = [
  ["format!", "format!(\"${1}\", ${0})"],
  ["println!", "println!(\"${1}\", ${0});"],
  ["vec!", "vec![${0}]"],
  ["todo!", "todo!()"],
  ["unimplemented!", "unimplemented!()"],
  ["assert!", "assert!(${1:condition});"],
  ["assert_eq!", "assert_eq!(${1:left}, ${2:right});"],
  ["panic!", "panic!(\"${0}\")"],
  ["dbg!", "dbg!(${0})"],
];

// ---------------------------------------------------------------------------
// Helpers: context detection and component discovery.
// ---------------------------------------------------------------------------

function markdown(text) {
  const md = new vscode.MarkdownString(text);
  md.isTrusted = false;
  return md;
}

function item(label, kind, insertText, detail, doc, range) {
  const completion = new vscode.CompletionItem(label, kind);
  if (insertText !== undefined) {
    completion.insertText = new vscode.SnippetString(insertText);
  }
  if (detail) completion.detail = detail;
  if (doc) completion.documentation = markdown(doc);
  if (range) completion.range = range;
  return completion;
}

// Scan text for component definitions: `#[component] pub fn Name(...)` and
// plain `pub fn Name(...) -> Element`.
function componentsInText(text) {
  const found = new Map();
  const annotated = /#\[component\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?fn\s+([A-Za-z_]\w*)\s*\(([^)]*)\)/g;
  for (const match of text.matchAll(annotated)) {
    found.set(match[1], { name: match[1], params: match[2].trim() });
  }
  const returning = /(?:pub(?:\([^)]*\))?\s+)?fn\s+([A-Z]\w*)\s*\(([^)]*)\)\s*->\s*Element\b/g;
  for (const match of text.matchAll(returning)) {
    if (!found.has(match[1])) {
      found.set(match[1], { name: match[1], params: match[2].trim() });
    }
  }
  return found;
}

async function workspaceComponents(document) {
  const components = componentsInText(document.getText());
  try {
    const files = await vscode.workspace.findFiles(
      "**/*.{rsx,rs}",
      "**/{target,node_modules}/**",
      60,
    );
    for (const uri of files) {
      if (uri.toString() === document.uri.toString()) continue;
      const bytes = await vscode.workspace.fs.readFile(uri);
      const text = Buffer.from(bytes).toString("utf8");
      for (const [name, info] of componentsInText(text)) {
        if (!components.has(name)) components.set(name, { ...info, uri });
      }
    }
  } catch {
    // Workspace scan is best-effort; document-local components still work.
  }
  return components;
}

// A `<Name ...>` match is not always markup. In the Rust parts of an
// .rsx file the same shape is a generic argument list (`Vec<Element>`),
// `HashMap<String, Element>`, `foo::<Element>()`, `fn render<T: Clone>()`)
// or a comparison (`a <b && c> d`). Treating those as tags reported every
// `Vec<Element>` as "Tag <Element> is never closed", so decide from the
// context around the match instead of the shape alone.
//
// The tag itself also has to be scanned, not regex-matched: a `>` inside a
// braced attribute expression does not end the tag. That covers the arrow
// in a render prop (`render={|props| -> Element { ... }}`), comparisons
// (`data-ok={a > b}`) and generics (`items={Vec::<Element>::new()}`),
// all of which used to truncate the tag at the first `>` and then report
// the real closing tag as unmatched.

// Length of the Rust char literal starting at `index`, or 0 when the
// quote starts a lifetime instead (`'static`, `'a`).
function charLiteralLength(text, index) {
  const match = /^'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F_]+\}|.)|[^\\'])'/
    .exec(text.slice(index, index + 16));
  return match ? match[0].length : 0;
}

// Index just past the string, char literal or comment starting at
// `index`, or -1 when none starts there. Lifetimes are not strings.
function skipQuotedOrComment(text, index) {
  const character = text[index];
  if (character === "\"" || (character === "r" && /^r#*"/.test(text.slice(index, index + 8)))) {
    const raw = /^r(#+)"/.exec(text.slice(index, index + 8));
    if (raw) {
      const end = text.indexOf(`"${raw[1]}`, index + raw[0].length);
      return end === -1 ? text.length : end + raw[1].length + 1;
    }
    let i = index + 1;
    while (i < text.length) {
      if (text[i] === "\\") i += 2;
      else if (text[i] === "\"") return i + 1;
      else i += 1;
    }
    return text.length;
  }
  if (character === "'") {
    const length = charLiteralLength(text, index);
    return length ? index + length : -1;
  }
  if (character === "/" && text[index + 1] === "/") {
    const end = text.indexOf("\n", index);
    return end === -1 ? text.length : end;
  }
  if (character === "/" && text[index + 1] === "*") {
    let depth = 1;
    let i = index + 2;
    while (i < text.length && depth > 0) {
      if (text[i] === "/" && text[i + 1] === "*") { depth += 1; i += 2; }
      else if (text[i] === "*" && text[i + 1] === "/") { depth -= 1; i += 2; }
      else i += 1;
    }
    return i;
  }
  return -1;
}

// Every `<Name ...>` candidate in `text`, with the closing `>` found by
// scanning past quoted strings and balanced `{...}` attribute
// expressions, so `->`, `>=` and generic `>` inside braces never end a
// tag early. Candidates inside an attribute expression (nested markup in
// a render prop) belong to that expression and are not reported twice.
function scanTags(text) {
  const tags = [];
  const pattern = /<(\/?)([A-Za-z][\w:-]*)/g;
  let match;
  while ((match = pattern.exec(text)) !== null) {
    const [, closing, name] = match;
    const attrsStart = match.index + match[0].length;
    const end = tagEndIndex(text, attrsStart);
    if (end === -1) {
      // Unterminated candidate (`<div` while typing, or a comparison
      // whose `>` never comes): move past the `<` and keep looking.
      pattern.lastIndex = match.index + 1;
      continue;
    }
    const selfClosing = text[end - 1] === "/";
    tags.push({
      index: match.index,
      whole: text.slice(match.index, end + 1),
      closing: Boolean(closing),
      name,
      attrs: text.slice(attrsStart, selfClosing ? end - 1 : end),
      selfClosing,
    });
    pattern.lastIndex = end + 1;
    // Raw-text elements: <script> holds JavaScript and <style> holds
    // CSS, so `<` and braces inside are not markup. Skip straight to
    // the matching close tag; only that close tag is reported.
    if (!closing && !selfClosing && (name === "script" || name === "style")) {
      const close = new RegExp(`</${name}(?=[\\s/>])`, "gi");
      close.lastIndex = end + 1;
      const found = close.exec(text);
      pattern.lastIndex = found ? found.index : text.length;
    }
  }
  return tags;
}

// Index of the `>` that ends the tag whose attributes start at
// `attrsStart`, or -1 when the tag is not closed yet. A `>` inside a
// braced expression (`->`, `>=`, generics) or a string does not count.
function tagEndIndex(text, attrsStart) {
  let i = attrsStart;
  let braceDepth = 0;
  while (i < text.length) {
    const skipped = skipQuotedOrComment(text, i);
    if (skipped !== -1) { i = skipped; continue; }
    const character = text[i];
    if (character === "{") braceDepth += 1;
    else if (character === "}") braceDepth = Math.max(0, braceDepth - 1);
    else if (character === ">" && braceDepth === 0) return i;
    else if (character === "<" && braceDepth === 0 && i > attrsStart) return -1;
    i += 1;
  }
  return -1;
}

// Index of the `<` of the tag the cursor is still inside, or -1. The
// arrow in `fn f() -> Element` and in a render prop, generic brackets
// and comparisons must not look like a tag opening or closing here.
function openTagIndex(prefix) {
  for (let open = prefix.lastIndexOf("<"); open !== -1;
       open = open === 0 ? -1 : prefix.lastIndexOf("<", open - 1)) {
    const rest = prefix.slice(open + 1);
    const name = /^\/?([A-Za-z][\w:-]*)?/.exec(rest);
    if (!name || (rest && !/^[\/?A-Za-z]/.test(rest))) continue;
    const before = prefix.slice(0, open);
    // Generic argument list, not markup: `Vec<El`, `collect::<Vec<El`.
    if (before.endsWith("::")) continue;
    const previous = before.match(/([A-Za-z_]\w*)$/);
    if (previous && /^[A-Z]/.test(previous[1])) continue;
    const attrsStart = open + 1 + name[0].length;
    if (tagEndIndex(prefix, attrsStart) === -1) return open;
  }
  return -1;
}

// Attribute list with every quoted string and balanced `{...}`
// expression collapsed, so what is left can be checked for shape.
function bareAttributes(attrs) {
  let bare = "";
  let i = 0;
  while (i < attrs.length) {
    const skipped = skipQuotedOrComment(attrs, i);
    if (skipped !== -1) { bare += "\"\""; i = skipped; continue; }
    if (attrs[i] === "{") {
      let depth = 0;
      while (i < attrs.length) {
        const inner = skipQuotedOrComment(attrs, i);
        if (inner !== -1) { i = inner; continue; }
        if (attrs[i] === "{") depth += 1;
        else if (attrs[i] === "}") {
          depth -= 1;
          if (depth === 0) { i += 1; break; }
        }
        i += 1;
      }
      bare += "{}";
      continue;
    }
    bare += attrs[i];
    i += 1;
  }
  return bare;
}

function isMarkupTag(text, tag) {
  const { closing, name, attrs, selfClosing } = Array.isArray(tag)
    ? { closing: tag[1], name: tag[2], attrs: tag[3], selfClosing: tag[4] }
    : tag;
  const index = tag.index ?? 0;
  // Closing and self-closing tags have no Rust lookalike.
  if (closing || selfClosing) return true;

  // A name ending in a colon is a bounded type parameter (`<T: Clone>`);
  // the colon is part of the name pattern, so it never reaches `attrs`.
  if (name.endsWith(":")) return false;

  // Whatever follows the name must look like an attribute list: names with
  // optional quoted or braced values, boolean attributes and spreads.
  // Generic lists fail this (`<String, Element>`, `<T: Clone>`,
  // `<Item = Element>`, `<dyn Fn() -> Element>`), as do comparisons.
  const bare = bareAttributes(attrs);
  if (!/^(\s+(\{\}|[A-Za-z_][\w:.-]*(\s*=\s*(""|\{\}))?))*\s*$/.test(bare)) {
    return false;
  }

  // A lone capital is a type parameter (`fn render<T>`), not a component.
  if (/^[A-Z]$/.test(name) && !attrs.trim()) return false;

  const before = text.slice(0, index);
  // Turbofish: `collect::<Vec<Element>>()`.
  if (before.endsWith("::")) return false;
  const previous = before.match(/([A-Za-z_]\w*)$/);
  if (previous) {
    const word = previous[1];
    // A generic argument glued to a type name: `Vec<Element>`,
    // `State<i32>`, `Option<String>`, `struct Foo<T>`. Markup text glued
    // to a tag keeps working when the word is lowercase (`text<span>`),
    // and a known Rust type is never a component name (`foo<Element>`).
    if (/^[A-Z]/.test(word) || rustTypes.includes(name)) return false;
  }
  return true;
}

// Stack of currently open (non-void) tags in `text`, innermost last.
function openTagStack(text) {
  const stack = [];
  for (const tag of scanTags(text)) {
    if (!isMarkupTag(text, tag)) continue;
    const { closing, name, selfClosing } = tag;
    if (closing) {
      const index = stack.lastIndexOf(name);
      if (index >= 0) stack.length = index;
    } else if (!selfClosing && !voidTags.has(name)) {
      stack.push(name);
    }
  }
  return stack;
}

function insideAttributeValue(text) {
  let quote = null;
  let braceDepth = 0;
  let escaped = false;
  for (const character of text) {
    if (quote) {
      if (escaped) escaped = false;
      else if (character === "\\") escaped = true;
      else if (character === quote) quote = null;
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

function braceDepthAt(text) {
  let depth = 0;
  let quote = null;
  let escaped = false;
  for (const character of text) {
    if (quote) {
      if (escaped) escaped = false;
      else if (character === "\\") escaped = true;
      else if (character === quote) quote = null;
    } else if (character === "\"") {
      quote = character;
    } else if (character === "{") {
      depth += 1;
    } else if (character === "}") {
      depth = Math.max(0, depth - 1);
    }
  }
  return depth;
}

function attributesForTag(tagName) {
  const seen = new Set();
  const result = [];
  const push = (name, insertion, detail) => {
    if (seen.has(name)) return;
    seen.add(name);
    result.push([name, insertion, detail]);
  };
  for (const [name, insertion] of tagAttributes[tagName] ?? []) {
    push(name, insertion, `<${tagName}> attribute`);
  }
  for (const [name, insertion, detail] of globalAttributes) {
    push(name, insertion, detail);
  }
  for (const name of ariaAttributes) {
    push(name, `${name}="$0"`, "ARIA attribute");
  }
  for (const name of events) {
    push(name, `${name}={move |event| $0}`, "Event handler");
  }
  return result;
}

function valuesForAttribute(tagName, attribute) {
  return (
    attributeValues[tagName]?.[attribute] ??
    attributeValues[""][attribute] ??
    []
  );
}

// ---------------------------------------------------------------------------
// Providers.
// ---------------------------------------------------------------------------

async function provideCompletions(document, position) {
  const prefix = document.getText(
    new vscode.Range(new vscode.Position(0, 0), position),
  );
  const line = document.lineAt(position.line).text.slice(0, position.character);

  const open = openTagIndex(prefix);

  // Attribute value: <input type="te|
  const valueMatch = open === -1 ? null : prefix.slice(open + 1).match(
    /^([A-Za-z][\w:-]*)[\s\S]*?\s([A-Za-z_:][\w:.-]*)\s*=\s*(["'])([^"']*)$/,
  );
  if (valueMatch) {
    const [, tagName, attribute, , typed] = valueMatch;
    const values = valuesForAttribute(tagName.toLowerCase(), attribute);
    if (values.length > 0) {
      const range = new vscode.Range(
        position.translate(0, -typed.length),
        position,
      );
      return values
        .filter((value) => value.startsWith(typed))
        .map((value) =>
          item(value, vscode.CompletionItemKind.EnumMember, value,
            `${attribute} value`, undefined, range),
        );
    }
    return undefined;
  }

  const inTag = open !== -1 && braceDepthAt(prefix.slice(open)) === 0;

  if (inTag) {
    const tagPrefix = prefix.slice(open + 1);

    // Tag name: <di| or </di|
    if (/^\/?[A-Za-z][\w:-]*$/.test(tagPrefix) || /^\/?$/.test(tagPrefix)) {
      const closingTag = tagPrefix.startsWith("/");
      const typed = tagPrefix.replace(/^\//, "");
      const range = new vscode.Range(position.translate(0, -typed.length), position);
      const results = [];

      if (closingTag) {
        // Suggest the innermost open tag first.
        const stack = openTagStack(prefix.slice(0, open));
        const innermost = stack[stack.length - 1];
        if (innermost && innermost.startsWith(typed)) {
          const closeItem = item(
            innermost,
            vscode.CompletionItemKind.Class,
            `${innermost}>`,
            "Close innermost open tag",
            tagDocs[innermost],
            range,
          );
          closeItem.sortText = "0";
          results.push(closeItem);
        }
      }

      for (const tag of tags) {
        if (!tag.startsWith(typed) || (closingTag && voidTags.has(tag))) continue;
        if (closingTag && results.some((r) => r.label === tag)) continue;
        results.push(
          item(
            tag,
            vscode.CompletionItemKind.Class,
            closingTag ? `${tag}>` : voidTags.has(tag) ? `${tag} $0/>` : `${tag}>$0</${tag}>`,
            voidTags.has(tag) ? "Void HTML element" : "HTML element",
            tagDocs[tag],
            range,
          ),
        );
      }

      if (!closingTag && (/^[A-Z]/.test(typed) || typed === "")) {
        const components = await workspaceComponents(document);
        for (const [name, info] of components) {
          if (!name.startsWith(typed)) continue;
          const props = info.params
            ? info.params
                .split(",")
                .map((param) => param.split(":")[0].trim())
                .filter((param) => /^[a-z_]\w*$/.test(param))
            : [];
          const propText = props
            .map((prop, index) => ` ${prop}={$\{${index + 1}:${prop}\}}`)
            .join("");
          results.push(
            item(
              name,
              vscode.CompletionItemKind.Constructor,
              `${name}${propText} $0/>`,
              "Rediv component",
              `\`fn ${name}(${info.params}) -> Element\``,
              range,
            ),
          );
        }
        // Fragment shorthand.
        if ("fragment".startsWith(typed.toLowerCase())) {
          results.push(
            item("fragment <>", vscode.CompletionItemKind.Snippet,
              ">$0</>", "RSX fragment", "Group children without a wrapper element.", range),
          );
        }
      }
      return results;
    }

    // Attribute name inside an opening tag: <div cl|
    const attrMatch = tagPrefix.match(/^([A-Za-z][\w:-]*)\s+(?:[\s\S]*\s)?([\w:-]*)$/);
    if (attrMatch && !insideAttributeValue(tagPrefix.slice(attrMatch[1].length))) {
      const tagName = attrMatch[1].toLowerCase();
      const typed = attrMatch[2];
      const range = new vscode.Range(position.translate(0, -typed.length), position);
      const alreadyUsed = new Set(
        [...tagPrefix.matchAll(/\s([A-Za-z_:][\w:.-]*)\s*=/g)].map((m) => m[1]),
      );
      return attributesForTag(tagName)
        .filter(([name]) => name.startsWith(typed) && !alreadyUsed.has(name))
        .map(([name, insertion, detail]) =>
          item(
            name,
            name.startsWith("on")
              ? vscode.CompletionItemKind.Event
              : vscode.CompletionItemKind.Property,
            insertion,
            detail,
            name.startsWith("bind:")
              ? "Two-way binding between the element and component state."
              : undefined,
            range,
          ),
        );
    }
    return undefined;
  }

  // Method call after a dot inside an expression: {count.|
  const methodMatch = line.match(/\.([\w]*)$/);
  if (methodMatch && braceDepthAt(prefix) > 0) {
    const typed = methodMatch[1];
    const range = new vscode.Range(position.translate(0, -typed.length), position);
    return stateMethods
      .filter(([name]) => name.startsWith(typed))
      .map(([name, insertion, doc]) =>
        item(name, vscode.CompletionItemKind.Method, insertion,
          "State method", doc, range),
      );
  }

  // Rust expression / component body: helpers, keywords, types, macros.
  const wordMatch = line.match(/([A-Za-z_][\w]*)?$/);
  const typed = wordMatch?.[1] ?? "";
  const inExpression = braceDepthAt(prefix) > 0 || /^\s*$/.test(line.slice(0, line.length - typed.length));
  if (inExpression && (typed.length > 0 || /\{\s*$/.test(line))) {
    const range = new vscode.Range(position.translate(0, -typed.length), position);
    const results = [];
    for (const [name, helper] of Object.entries(helpers)) {
      if (!name.startsWith(typed)) continue;
      results.push(
        item(name, vscode.CompletionItemKind.Function, helper.snippet,
          helper.signature, helper.doc, range),
      );
    }
    for (const [name, insertion] of rustKeywords) {
      if (!name.startsWith(typed)) continue;
      results.push(
        item(name, vscode.CompletionItemKind.Keyword, insertion,
          "Rust keyword", undefined, range),
      );
    }
    for (const name of rustTypes) {
      if (!name.startsWith(typed)) continue;
      results.push(
        item(name, vscode.CompletionItemKind.Class, name,
          "Rust / Rediv type", undefined, range),
      );
    }
    for (const [name, insertion] of rustMacros) {
      if (!name.startsWith(typed)) continue;
      results.push(
        item(name, vscode.CompletionItemKind.Function, insertion,
          "Rust macro", undefined, range),
      );
    }
    const components = componentsInText(document.getText());
    for (const name of components.keys()) {
      if (!name.startsWith(typed)) continue;
      results.push(
        item(name, vscode.CompletionItemKind.Constructor, `${name}()`,
          "Rediv component", undefined, range),
      );
    }
    return results;
  }

  return undefined;
}

function provideHover(document, position) {
  const range = document.getWordRangeAtPosition(position, /[A-Za-z_][\w:-]*/);
  if (!range) return undefined;
  const word = document.getText(range);
  const line = document.lineAt(position.line).text;

  if (helpers[word]) {
    const helper = helpers[word];
    return new vscode.Hover(
      markdown(`\`\`\`rust\n${helper.signature}\n\`\`\`\n\n${helper.doc}`),
      range,
    );
  }
  if (tagDocs[word] && new RegExp(`</?${word}\\b`).test(line)) {
    return new vscode.Hover(markdown(`**<${word}>** — ${tagDocs[word]}`), range);
  }
  if (word.startsWith("bind:")) {
    return new vscode.Hover(
      markdown("**Two-way binding** — keeps the element and component state in sync in both directions."),
      range,
    );
  }
  if (events.includes(word)) {
    return new vscode.Hover(
      markdown(`**${word}** — event handler. Pass a closure: \`${word}={move |event| ...}\`.`),
      range,
    );
  }
  if (ariaAttributes.includes(word)) {
    return new vscode.Hover(
      markdown(`**${word}** — ARIA attribute for assistive technology.`),
      range,
    );
  }
  const global = globalAttributes.find(([name]) => name === word);
  if (global) {
    return new vscode.Hover(markdown(`**${word}** — ${global[2]}.`), range);
  }
  const components = componentsInText(document.getText());
  if (components.has(word)) {
    const info = components.get(word);
    return new vscode.Hover(
      markdown(`\`\`\`rust\nfn ${word}(${info.params}) -> Element\n\`\`\`\n\nRediv component.`),
      range,
    );
  }
  return undefined;
}

function provideSignatureHelp(document, position) {
  const prefix = document.getText(
    new vscode.Range(new vscode.Position(0, 0), position),
  );
  const match = prefix.match(/([A-Za-z_]\w*)\s*\(([^()]*)$/);
  if (!match || !helpers[match[1]]) return undefined;
  const helper = helpers[match[1]];
  if (helper.params.length === 0) return undefined;
  const signature = new vscode.SignatureInformation(
    helper.signature,
    markdown(helper.doc),
  );
  signature.parameters = helper.params.map(
    (param) => new vscode.ParameterInformation(param),
  );
  const help = new vscode.SignatureHelp();
  help.signatures = [signature];
  help.activeSignature = 0;
  help.activeParameter = Math.min(
    (match[2].match(/,/g) ?? []).length,
    helper.params.length - 1,
  );
  return help;
}

async function provideDefinition(document, position) {
  const range = document.getWordRangeAtPosition(position, /[A-Z][\w]*/);
  if (!range) return undefined;
  const word = document.getText(range);
  const definitionPattern = new RegExp(
    `(?:#\\[component\\]\\s*)?(?:pub(?:\\([^)]*\\))?\\s+)?fn\\s+(${word})\\s*\\(`,
  );

  const local = definitionPattern.exec(document.getText());
  if (local) {
    const offset = local.index + local[0].indexOf(word);
    return new vscode.Location(
      document.uri,
      document.positionAt(offset),
    );
  }

  const components = await workspaceComponents(document);
  const info = components.get(word);
  if (info?.uri) {
    const target = await vscode.workspace.openTextDocument(info.uri);
    const found = definitionPattern.exec(target.getText());
    if (found) {
      const offset = found.index + found[0].indexOf(word);
      return new vscode.Location(info.uri, target.positionAt(offset));
    }
  }
  return undefined;
}

function provideDocumentSymbols(document) {
  const text = document.getText();
  const symbols = [];
  const pattern = /(#\[component\]\s*)?(?:pub(?:\([^)]*\))?\s+)?(fn|struct|enum|trait)\s+([A-Za-z_]\w*)/g;
  for (const match of text.matchAll(pattern)) {
    const [, component, kind, name] = match;
    const start = document.positionAt(match.index);
    const nameStart = document.positionAt(match.index + match[0].lastIndexOf(name));
    const nameRange = new vscode.Range(
      nameStart,
      nameStart.translate(0, name.length),
    );
    const symbolKind =
      kind === "fn"
        ? vscode.SymbolKind.Function
        : kind === "struct"
          ? vscode.SymbolKind.Struct
          : kind === "enum"
            ? vscode.SymbolKind.Enum
            : vscode.SymbolKind.Interface;
    symbols.push(
      new vscode.DocumentSymbol(
        name,
        component ? "component" : kind,
        symbolKind,
        new vscode.Range(start, nameRange.end),
        nameRange,
      ),
    );
  }
  return symbols;
}

function provideFoldingRanges(document) {
  const text = document.getText();
  const ranges = [];
  const stack = [];
  for (const tag of scanTags(text)) {
    if (!isMarkupTag(text, tag)) continue;
    const { closing, name, selfClosing } = tag;
    const line = document.positionAt(tag.index).line;
    if (closing) {
      for (let i = stack.length - 1; i >= 0; i -= 1) {
        if (stack[i].name === name) {
          const openLine = stack[i].line;
          stack.length = i;
          if (line > openLine) {
            ranges.push(new vscode.FoldingRange(openLine, line - 1));
          }
          break;
        }
      }
    } else if (!selfClosing && !voidTags.has(name)) {
      stack.push({ name, line });
    }
  }
  return ranges;
}

// Diagnostics: mismatched / unclosed / void closing tags, duplicate
// attributes and handlers that are not closures.
function validateDocument(document, collection) {
  if (document.languageId !== "rsx") return;
  const text = document.getText();
  const diagnostics = [];
  const stack = [];

  for (const tag of scanTags(text)) {
    if (!isMarkupTag(text, tag)) continue;
    const { whole, closing, name, attrs, selfClosing } = tag;
    const start = document.positionAt(tag.index);
    const end = document.positionAt(tag.index + whole.length);
    const range = new vscode.Range(start, end);

    if (closing) {
      if (voidTags.has(name)) {
        diagnostics.push(new vscode.Diagnostic(
          range,
          `<${name}> is a void element and must not have a closing tag.`,
          vscode.DiagnosticSeverity.Warning,
        ));
        continue;
      }
      const top = stack[stack.length - 1];
      if (!top) {
        diagnostics.push(new vscode.Diagnostic(
          range,
          `Closing tag </${name}> has no matching opening tag.`,
          vscode.DiagnosticSeverity.Warning,
        ));
      } else if (top.name !== name) {
        const diagnostic = new vscode.Diagnostic(
          range,
          `Mismatched closing tag: expected </${top.name}> but found </${name}>.`,
          vscode.DiagnosticSeverity.Warning,
        );
        diagnostic.code = "rediv.mismatchedTag";
        diagnostic.data = top.name;
        diagnostics.push(diagnostic);
        const index = stack.map((entry) => entry.name).lastIndexOf(name);
        if (index >= 0) stack.length = index;
      } else {
        stack.pop();
      }
      continue;
    }

    // Duplicate attributes on one element.
    const seen = new Set();
    for (const attr of attrs.matchAll(/\s([A-Za-z_:][\w:.-]*)\s*(?:=|\s|$)/g)) {
      if (seen.has(attr[1])) {
        diagnostics.push(new vscode.Diagnostic(
          range,
          `Duplicate attribute "${attr[1]}" on <${name}>.`,
          vscode.DiagnosticSeverity.Warning,
        ));
      }
      seen.add(attr[1]);
    }

    // Event handlers should be closures in braces, not strings.
    for (const handler of attrs.matchAll(/\s(on[a-z]+)\s*=\s*"/g)) {
      diagnostics.push(new vscode.Diagnostic(
        range,
        `${handler[1]} should be a Rust closure: ${handler[1]}={move |event| ...}.`,
        vscode.DiagnosticSeverity.Information,
      ));
    }

    if (!selfClosing && !voidTags.has(name)) {
      stack.push({ name, range });
    }
  }

  for (const entry of stack) {
    diagnostics.push(new vscode.Diagnostic(
      entry.range,
      `Tag <${entry.name}> is never closed.`,
      vscode.DiagnosticSeverity.Warning,
    ));
  }

  collection.set(document.uri, diagnostics);
}

function activate(context) {
  const selector = { language: "rsx" };

  context.subscriptions.push(
    vscode.languages.registerCompletionItemProvider(
      selector,
      { provideCompletionItems: provideCompletions },
      "<",
      "/",
      " ",
      "{",
      ".",
      "\"",
      "'",
      "=",
    ),
    vscode.languages.registerHoverProvider(selector, { provideHover }),
    vscode.languages.registerSignatureHelpProvider(
      selector,
      { provideSignatureHelp },
      "(",
      ",",
    ),
    vscode.languages.registerDefinitionProvider(selector, { provideDefinition }),
    vscode.languages.registerDocumentSymbolProvider(selector, {
      provideDocumentSymbols,
    }),
    vscode.languages.registerFoldingRangeProvider(selector, {
      provideFoldingRanges,
    }),
    vscode.languages.registerCodeActionsProvider(
      selector,
      {
        provideCodeActions(document, _range, actionContext) {
          return actionContext.diagnostics
            .filter((diagnostic) => diagnostic.code === "rediv.mismatchedTag")
            .map((diagnostic) => {
              const action = new vscode.CodeAction(
                `Change closing tag to </${diagnostic.data}>`,
                vscode.CodeActionKind.QuickFix,
              );
              action.diagnostics = [diagnostic];
              action.edit = new vscode.WorkspaceEdit();
              action.edit.replace(
                document.uri,
                diagnostic.range,
                `</${diagnostic.data}>`,
              );
              return action;
            });
        },
      },
      { providedCodeActionKinds: [vscode.CodeActionKind.QuickFix] },
    ),
  );

  const diagnostics = vscode.languages.createDiagnosticCollection("rediv-rsx");
  context.subscriptions.push(diagnostics);
  let timer;
  const scheduleValidation = (document) => {
    clearTimeout(timer);
    timer = setTimeout(() => validateDocument(document, diagnostics), 300);
  };
  if (vscode.window.activeTextEditor) {
    validateDocument(vscode.window.activeTextEditor.document, diagnostics);
  }
  context.subscriptions.push(
    vscode.workspace.onDidOpenTextDocument((document) =>
      validateDocument(document, diagnostics),
    ),
    vscode.workspace.onDidChangeTextDocument((event) =>
      scheduleValidation(event.document),
    ),
    vscode.workspace.onDidCloseTextDocument((document) =>
      diagnostics.delete(document.uri),
    ),
  );

  context.subscriptions.push(
    vscode.commands.registerCommand("rediv.insertComponent", async () => {
      const editor = vscode.window.activeTextEditor;
      if (!editor) return;
      await editor.insertSnippet(
        new vscode.SnippetString(
          "#[component]\npub fn ${1:ComponentName}() -> Element {\n    ${0:<div></div>}\n}\n",
        ),
      );
    }),
    vscode.commands.registerCommand("rediv.wrapSelection", async () => {
      const editor = vscode.window.activeTextEditor;
      if (!editor || editor.selection.isEmpty) return;
      const tag = await vscode.window.showInputBox({
        prompt: "Tag to wrap the selection in",
        value: "div",
        validateInput: (value) =>
          /^[A-Za-z][\w:-]*$/.test(value) ? undefined : "Enter a valid tag name",
      });
      if (!tag) return;
      const selected = editor.document.getText(editor.selection);
      await editor.edit((builder) => {
        builder.replace(editor.selection, `<${tag}>${selected}</${tag}>`);
      });
    }),
    vscode.commands.registerCommand("rediv.openReadme", async () => {
      const uri = vscode.Uri.joinPath(context.extensionUri, "README.md");
      const doc = await vscode.workspace.openTextDocument(uri);
      await vscode.window.showTextDocument(doc, { preview: true });
    }),
  );
}

function deactivate() {}

module.exports = {
  activate,
  deactivate,
  // Exported for tests.
  _internals: {
    tags,
    voidTags,
    events,
    ariaAttributes,
    helpers,
    componentsInText,
    isMarkupTag,
    scanTags,
    openTagIndex,
    openTagStack,
    validateDocument,
    provideFoldingRanges,
    attributesForTag,
    valuesForAttribute,
    braceDepthAt,
  },
};
