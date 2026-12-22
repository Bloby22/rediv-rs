// Regression tests for RSX diagnostics, run with plain Node:
//   node test/diagnostics.test.js
// The `vscode` module is mocked below; no VS Code instance is needed.
const fs = require("fs");
const path = require("path");
const Module = require("module");

class Position {
  constructor(line, character) { this.line = line; this.character = character; }
  translate(dl, dc) { return new Position(this.line + dl, this.character + dc); }
}
class Range {
  constructor(start, end) { this.start = start; this.end = end; }
}
class Diagnostic {
  constructor(range, message, severity) {
    this.range = range; this.message = message; this.severity = severity;
  }
}
class FoldingRange {
  constructor(start, end) { this.start = start; this.end = end; }
}
const vscodeMock = {
  Position, Range, Diagnostic, FoldingRange,
  DiagnosticSeverity: { Warning: 1, Information: 2 },
  MarkdownString: class { },
  CompletionItem: class { },
  SnippetString: class { },
};
const originalLoad = Module._load;
Module._load = function (request, ...args) {
  if (request === "vscode") return vscodeMock;
  return originalLoad.call(this, request, ...args);
};

const ext = require("../extension.js");
const { validateDocument, openTagStack, provideFoldingRanges, openTagIndex } = ext._internals;

function fakeDocument(text) {
  return {
    languageId: "rsx",
    uri: "file:///test.rsx",
    getText: () => text,
    positionAt(offset) {
      const before = text.slice(0, offset);
      const lines = before.split("\n");
      return new Position(lines.length - 1, lines[lines.length - 1].length);
    },
  };
}
function diagnosticsFor(text) {
  let result = null;
  validateDocument(fakeDocument(text), { set: (uri, diags) => { result = diags; } });
  return result.map((d) => d.message);
}

let failures = 0;
function check(label, actual, expected) {
  const ok = JSON.stringify(actual) === JSON.stringify(expected);
  console.log(`${ok ? "PASS" : "FAIL"} ${label}: ${JSON.stringify(actual)}`);
  if (!ok) { failures += 1; console.log(`  expected: ${JSON.stringify(expected)}`); }
}

// The exact reported false positives.
check("Vec<Element> declaration", diagnosticsFor(
  "let bars: Vec<Element> = heights.iter().collect();"), []);
check("Vec<Element> return type", diagnosticsFor(
  "fn service_cards() -> Vec<Element> { todo!() }"), []);
check("Vec<Element> with call", diagnosticsFor(
  "let credits: Vec<Element> = credits_for(&current).into_iter().map(credit_card).collect();"), []);

// Other Rust generics and comparisons must not become tags.
check("nested generic", diagnosticsFor("let x: Vec<Vec<Element>> = vec![];"), []);
check("two-arg generic", diagnosticsFor("let m: HashMap<String, Element> = todo!();"), []);
check("generic of generic", diagnosticsFor("let m: HashMap<String, Vec<Element>> = todo!();"), []);
check("Option<String>", diagnosticsFor("let s: Option<String> = None;"), []);
check("State<i32>", diagnosticsFor("let s: State<i32> = use_state(|| 0);"), []);
check("turbofish", diagnosticsFor("let v = items.collect::<Vec<Element>>();"), []);
check("turbofish type", diagnosticsFor("let v = parse::<Element>(input);"), []);
check("fn type param", diagnosticsFor("fn render<T>(value: T) -> Element { todo!() }"), []);
check("fn bounded type param", diagnosticsFor("fn render<T: Clone>(value: T) {}"), []);
check("struct generic", diagnosticsFor("struct Foo<T> { value: T }"), []);
check("impl generic", diagnosticsFor("impl<T: Clone> Foo<T> {}"), []);
check("associated type", diagnosticsFor("fn f(x: impl IntoIterator<Item = Element>) {}"), []);
check("dyn Fn", diagnosticsFor("let f: Box<dyn Fn() -> Element> = todo!();"), []);
check("comparison", diagnosticsFor("if a <b && c> d { }"), []);
check("generic in markup expr", diagnosticsFor(
  "<div>{items.iter().collect::<Vec<Element>>()}</div>"), []);

// Real markup still diagnosed.
check("unclosed div", diagnosticsFor("<div><span>hi</span>"),
  ["Tag <div> is never closed."]);
check("unclosed component", diagnosticsFor("<Card><p>hi</p>"),
  ["Tag <Card> is never closed."]);
check("mismatched", diagnosticsFor("<div></span>"),
  ["Mismatched closing tag: expected </div> but found </span>.",
   "Tag <div> is never closed."]);
check("balanced markup with generics around", diagnosticsFor(
  "fn f() -> Vec<Element> { <main class=\"page\"><h1>Hi</h1><Card /></main> }"), []);
check("text glued to tag", diagnosticsFor("<p>text<span>hi</span></p>"), []);
check("duplicate attribute", diagnosticsFor("<div class=\"a\" class=\"b\"></div>"),
  ["Duplicate attribute \"class\" on <div>."]);
check("string handler", diagnosticsFor("<button onclick=\"go()\"></button>"),
  ["onclick should be a Rust closure: onclick={move |event| ...}."]);
check("void closing", diagnosticsFor("<div><br></br></div>"),
  ["<br> is a void element and must not have a closing tag."]);
check("spread and boolean attrs", diagnosticsFor("<input {...props} disabled />"), []);
check("braced attr", diagnosticsFor("<a href={url} target=\"_blank\">x</a>"), []);

// Arrows: `->` in a signature is fine, and a `>` inside a braced
// attribute expression must not end the tag early.
check("arrow return type", diagnosticsFor(
  "fn icon() -> Element { <div>hi</div> }"), []);
check("arrow generic return type", diagnosticsFor(
  "fn service_cards() -> Vec<Element> { vec![] }"), []);
check("fn pointer arrow", diagnosticsFor(
  "let f: fn(i32) -> Element = todo!(); <div>hi</div>"), []);
check("arrow in render prop", diagnosticsFor(
  "<Card render={|props| -> Element { <div>hi</div> }}></Card>"), []);
check("arrow in handler closure", diagnosticsFor(
  "<button onclick={move |_| { let f = |x: i32| -> i32 { x + 1 }; }}>go</button>"), []);
check("comparison in attribute", diagnosticsFor(
  "<div data-ok={a > b}>hi</div>"), []);
check("generic in attribute", diagnosticsFor(
  "<Card items={Vec::<Element>::new()}></Card>"), []);
check("lifetime and arrow in attribute", diagnosticsFor(
  "<Card render={|name: &'static str| -> Element { <span>{name}</span> }}></Card>"), []);
check("spread on open tag", diagnosticsFor(
  "<div {...props}>hi</div>"), []);
check("unclosed tag with arrow attribute still reported", diagnosticsFor(
  "<Card render={|props| -> Element { <div/> }}>"),
  ["Tag <Card> is never closed."]);
check("openTagStack with arrow attribute",
  openTagStack("<Card render={|p| -> Element { <div/> }}><section>"),
  ["Card", "section"]);
check("folding with arrow attribute",
  provideFoldingRanges(fakeDocument(
    "<Card render={|p| -> Element { <div/> }}>\nhi\n</Card>"))
    .map((r) => [r.start, r.end]), [[0, 1]]);

// Completion context: arrows and generics are not tag boundaries.
check("openTagIndex after arrow signature",
  openTagIndex("fn f() -> Element { <di"), 20);
check("openTagIndex inside generic", openTagIndex("fn f() -> Vec<El"), -1);
check("openTagIndex after closed tag and arrow",
  openTagIndex("<div>hi</div> -> "), -1);
check("openTagIndex after arrow attribute",
  openTagIndex("<Card render={|p| -> Element { <div/> }} cl"), 0);
check("openTagIndex at file start", openTagIndex("<div>text"), -1);

// `<>` is not a bracket pair, or the `>` of every `->` is painted as an
// unmatched closing bracket. A line ending in a generic is not a tag.
const languageConfig = JSON.parse(fs.readFileSync(
  path.join(__dirname, "..", "language-configuration.json"), "utf8"));
check("angle brackets are not a bracket pair",
  languageConfig.brackets.some(([open, close]) => open === "<" && close === ">"),
  false);
const increaseIndent = new RegExp(
  languageConfig.indentationRules.increaseIndentPattern);
check("generic return does not increase indent",
  increaseIndent.test("fn service_cards() -> Vec<Element>"), false);
check("opening tag increases indent",
  increaseIndent.test("  <div class=\"page\">"), true);

// openTagStack / folding share the fix.
check("openTagStack ignores generics",
  openTagStack("let x: Vec<Element> = v; <main><section>"), ["main", "section"]);
check("folding ignores generics",
  provideFoldingRanges(fakeDocument("let x: Vec<Element> = v;\n<div>\nhi\n</div>"))
    .map((r) => [r.start, r.end]), [[1, 2]]);

// The real file from the report: no diagnostics at all.
for (const example of ["vj-scut", "counter", "portfolio"]) {
  const file = path.join(__dirname, "..", "..", "..", "examples", example, "src", "main.rsx");
  if (fs.existsSync(file)) {
    check(`real examples/${example}/src/main.rsx`,
      diagnosticsFor(fs.readFileSync(file, "utf8")), []);
  }
}

// <script> is raw text: JavaScript inside is not markup, however many
// `<`, braces and tag-looking strings it contains.
check("script body is not parsed as markup",
  diagnosticsFor('<main><script>if (a < b) { el.innerHTML = "<div>"; }</script></main>'), []);
check("external script with attributes",
  diagnosticsFor('<script type="module" src="/app.js"></script>'), []);
check("unclosed script still reports",
  diagnosticsFor("<main><script>console.log(1)</main>").length > 0, true);
check("openTagStack skips script body",
  openTagStack('<main><script>const s = "<section>";</script>'), ["main"]);

console.log(failures === 0 ? "\nALL PASS" : `\n${failures} FAILURES`);
process.exit(failures === 0 ? 0 : 1);
