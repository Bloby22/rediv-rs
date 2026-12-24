//! `.rsx` to Rust.

#![cfg(feature = "compiler")]

use rediv::compiler::parser::transpile;

fn ok(source: &str) -> String {
    transpile(source).unwrap_or_else(|e| panic!("{}", e.render("test.rsx", source)))
}

#[test]
fn elements_attributes_events_and_text() {
    let out = ok(r#"let v = <a href="/x" hidden onclick={go} key={id}>Hi {name}!</a>;"#);
    for part in [
        r#"::rediv::runtime::el("a")"#,
        r#".attr("href", "/x")"#,
        r#".bool_attr("hidden", true)"#,
        r#".on("click", go)"#,
        ".key(",
        r#".child(::rediv::runtime::text("Hi "))"#,
        ".child(name)",
        r#".child(::rediv::runtime::text("!"))"#,
        ".build()",
    ] {
        assert!(out.contains(part), "{part} missing from {out}");
    }
}

#[test]
fn plain_rust_is_copied_unchanged() {
    let source = r##"
fn f<'a, T: Into<u8>>(x: &'a Vec<u8>) -> bool {
    let s = "<div>"; let r = r#"</p>"#; let c = '<'; // <b>
    let y = <u8 as Default>::default();
    let z = <Vec<u8>>::new();
    x.len() < 3 && y<4 || z.len() <s.len()
}
"##;
    assert_eq!(ok(source), source);
}

#[test]
fn markup_nests_inside_rust_inside_markup() {
    let out = ok("fn f() { <ul>{v.iter().map(|i| <li>{i}</li>).collect::<Vec<_>>()}</ul> }");
    assert!(out.contains(r#"el("li")"#), "{out}");
    assert!(!out.contains("<li>"), "{out}");
}

#[test]
fn components_with_parameters_get_a_props_struct() {
    let out = ok(
        "#[component]\npub fn Card(title: String, mut n: u32) -> Element { <p/> }\n\
                  fn f() { <Card n={1} title=\"a\" /> }\nfn g() { <ui::Spinner /> }",
    );
    assert!(out.contains("pub struct CardProps"), "{out}");
    assert!(
        out.contains("let CardProps { title, mut n } = props;"),
        "{out}"
    );
    assert!(out.contains("Card(CardProps { n: 1, title: "), "{out}");
    assert!(out.contains("ui::Spinner()"), "{out}");
}

#[test]
fn mistakes_are_reported_where_they_are() {
    for (source, line, message) in [
        ("fn f() {\n  <div></span>\n}", 2, "expected `</div>`"),
        ("fn f() {\n  <div>\n", 3, "expected `</div>`"),
        ("let a = <p class=x/>;", 1, "expected \"text\""),
        ("let a = <p>{for x in y}</p>;", 1, "unmatched"),
        ("#[component]\nfn A(x: &str) {}", 2, "named, owned type"),
    ] {
        let error = transpile(source).expect_err(source);
        if message != "unmatched" {
            assert!(
                error.message.contains(message),
                "{source}: {}",
                error.message
            );
        }
        assert_eq!(error.span.line, line, "{source}: {}", error.message);
    }
}

#[test]
fn absurd_nesting_is_an_error_not_a_crash() {
    for source in [
        format!("let a = {};", "<a>".repeat(5000)),
        format!("fn f() {{ <a k={{{}}}/> }}", "<b k={".repeat(5000)),
    ] {
        assert!(transpile(&source).is_err());
    }
}

#[test]
fn scoped_styles_mark_the_component_and_its_selectors() {
    let out = ok("#[component]\nfn A() -> Element {\n<div><style scoped>\n\
                  .x > p:hover, a::before { color: red }\n\
                  /* c, { */ @media (max-width: 1px) { b { content: \"},\" } }\n\
                  @keyframes k { from { top: 0 } }\n\
                  </style>{if true { <p/> }}<Child/></div>\n}\nfn plain() { <p/> }");
    let marker = &out[out.find("data-r-").expect("marker")..][..15];
    for part in [
        format!(".x > p:hover[{marker}], a[{marker}]::before {{"),
        format!("b[{marker}] {{"),
        "@keyframes k { from { top: 0 } }".to_string(),
        "Child()".to_string(),
    ] {
        assert!(
            out.replace("\\\"", "\"")
                .replace("\\n", "\n")
                .contains(&part),
            "{part}: {out}"
        );
    }
    // `div` and `p` carry it; the plain function's `p` does not.
    assert_eq!(
        out.matches(&format!(".attr(\"{marker}\", \"\")")).count(),
        2,
        "{out}"
    );
}

#[test]
fn scoped_style_mistakes() {
    for source in [
        "fn f() { <style scoped>a{}</style> }",
        "#[component]\nfn A() { <style scoped>a {</style> }",
        "#[component]\nfn A() { <style media=\"x\">a{}</style> }",
    ] {
        assert!(transpile(source).is_err(), "{source}");
    }
}
