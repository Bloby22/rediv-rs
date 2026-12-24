//! `<script>` in `.rsx` is a raw-text element: its JavaScript body is
//! never parsed as markup or Rust.

#![cfg(feature = "compiler")]

use rediv::compiler::analyze::html_rules::{is_raw_text_element, raw_text_end};
use rediv::compiler::frontend::ast::{Node, build};

#[test]
fn script_and_style_are_raw_text_elements() {
    assert!(is_raw_text_element("script"));
    assert!(is_raw_text_element("style"));
    assert!(!is_raw_text_element("div"));
    assert!(!is_raw_text_element("Script"));
}

#[test]
fn raw_text_ends_only_at_the_real_close_tag() {
    let source = "if (a < b) { el.innerHTML = \"</div>\"; } // </scriptx>\n</script >";
    let end = raw_text_end(source, "script", 0).expect("close tag");
    assert_eq!(&source[end..], "</script >");
    assert_eq!(raw_text_end("console.log(1)", "script", 0), None);
}

#[test]
fn ast_carries_the_raw_javascript() {
    let code = "if (a < b) { console.log({ ok: true }); }";
    match build::script(code) {
        Node::Script(node) => assert_eq!(node.code, code),
        other => panic!("expected a script node, got {other:?}"),
    }
}
