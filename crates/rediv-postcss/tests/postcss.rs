use rediv_postcss::{
    AutoprefixerPlugin, CustomMediaPlugin, CustomPropertiesPlugin, ImportPlugin, MinifyPlugin,
    NestingPlugin, Options, Processor, parse, plugin_fn, print,
};

#[test]
fn parses_and_prints_round_trip() {
    let css = "/* hi */\n.a, .b:hover {\n  color: red;\n  margin: 0 auto !important;\n}\n@media (min-width: 600px) {\n  .a {\n    display: flex;\n  }\n}\n";
    let sheet = parse(css).unwrap();
    assert_eq!(print(&sheet, Options::pretty()), css);
}

#[test]
fn parse_errors_have_positions() {
    let err = parse(".a { color: red;").unwrap_err();
    assert_eq!(err.line, 1);
    assert!(parse(".a { color red; }").is_err());
    assert!(parse("}").is_err());
    assert!(parse(".a { content: \"oops; }").is_err());
}

#[test]
fn nesting_flattens_ampersand_and_descendants() {
    let out = Processor::new()
        .use_plugin(NestingPlugin::new())
        .process(".card { color: red; &:hover { color: blue; } .title, .body { margin: 0; } }")
        .unwrap();
    assert!(out.css.contains(".card:hover"), "{}", out.css);
    assert!(out.css.contains(".card .title, .card .body"), "{}", out.css);
    assert!(!out.css.contains('&'), "{}", out.css);
}

#[test]
fn nesting_bubbles_media_queries() {
    let out = Processor::new()
        .use_plugin(NestingPlugin::new())
        .process(".a { color: red; @media (min-width: 600px) { color: blue; &:hover { color: green; } } }")
        .unwrap();
    assert!(
        out.css
            .contains("@media (min-width: 600px) {\n  .a {\n    color: blue;"),
        "{}",
        out.css
    );
    assert!(out.css.contains(".a:hover"), "{}", out.css);
}

#[test]
fn nesting_leaves_keyframes_alone() {
    let out = Processor::new()
        .use_plugin(NestingPlugin::new())
        .process("@keyframes spin { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }")
        .unwrap();
    assert!(out.css.contains("from {"), "{}", out.css);
    assert!(!out.css.contains("@keyframes spin from"), "{}", out.css);
}

#[test]
fn custom_media_replaces_queries() {
    let out = Processor::new()
        .use_plugin(CustomMediaPlugin::new())
        .process(
            "@media (--small) { .a { display: none; } } @custom-media --small (max-width: 600px);",
        )
        .unwrap();
    assert!(out.css.contains("@media (max-width: 600px)"), "{}", out.css);
    assert!(!out.css.contains("@custom-media"), "{}", out.css);

    let out = Processor::new()
        .use_plugin(CustomMediaPlugin::new())
        .process("@media (--nope) { .a { color: red; } }")
        .unwrap();
    assert_eq!(out.warnings.len(), 1);
}

#[test]
fn custom_properties_resolve_with_fallbacks() {
    let css = ":root { --brand: #7c3aed; --pad: 8px; } .a { color: var(--brand); padding: var(--pad); margin: var(--missing, 4px); }";
    let out = Processor::new()
        .use_plugin(CustomPropertiesPlugin::new())
        .process(css)
        .unwrap();
    assert!(out.css.contains("color: #7c3aed"), "{}", out.css);
    assert!(out.css.contains("margin: 4px"), "{}", out.css);
    assert!(!out.css.contains(":root"), "{}", out.css);

    let kept = Processor::new()
        .use_plugin(CustomPropertiesPlugin::new().preserve(true))
        .process(css)
        .unwrap();
    assert!(kept.css.contains("--brand: #7c3aed"), "{}", kept.css);
}

#[test]
fn custom_property_cycles_warn_instead_of_looping() {
    let out = Processor::new()
        .use_plugin(CustomPropertiesPlugin::new())
        .process(":root { --a: var(--b); --b: var(--a); } .x { color: var(--a); }")
        .unwrap();
    assert!(!out.warnings.is_empty());
}

#[test]
fn autoprefixer_adds_and_deduplicates_prefixes() {
    let out = Processor::new()
        .use_plugin(AutoprefixerPlugin::new())
        .process(".a { -webkit-user-select: none; user-select: none; position: sticky; } .b::placeholder { color: gray; }")
        .unwrap();
    assert_eq!(
        out.css.matches("-webkit-user-select").count(),
        1,
        "{}",
        out.css
    );
    assert!(out.css.contains("-moz-user-select: none"), "{}", out.css);
    assert!(out.css.contains("position: -webkit-sticky"), "{}", out.css);
    assert!(
        out.css.contains(".b::-webkit-input-placeholder"),
        "{}",
        out.css
    );
    assert!(out.css.contains(".b::placeholder"), "{}", out.css);

    let no_moz = Processor::new()
        .use_plugin(AutoprefixerPlugin::new().moz(false))
        .process(".a { user-select: none; }")
        .unwrap();
    assert!(!no_moz.css.contains("-moz-"), "{}", no_moz.css);
}

#[test]
fn import_inlines_relative_files_and_media() {
    let imports = ImportPlugin::new()
        .add("css/reset.css", "* { margin: 0; }")
        .add(
            "css/theme.css",
            "@import \"./reset.css\"; .t { color: red; }",
        );
    let out = Processor::new()
        .use_plugin(imports)
        .process("@import \"css/theme.css\"; @import url(css/reset.css) print; .a { color: blue; }")
        .unwrap();
    assert!(out.css.contains("margin: 0"), "{}", out.css);
    assert!(out.css.contains("@media print"), "{}", out.css);
    assert!(!out.css.contains("@import"), "{}", out.css);
}

#[test]
fn import_reports_cycles_and_missing_files() {
    let imports = ImportPlugin::new()
        .add("a.css", "@import \"b.css\"; .a { color: red; }")
        .add("b.css", "@import \"a.css\"; .b { color: blue; }");
    let out = Processor::new()
        .use_plugin(imports)
        .process(
            "@import \"a.css\"; @import \"missing.css\"; @import \"https://example.com/x.css\";",
        )
        .unwrap();
    assert!(out.css.contains(".a"), "{}", out.css);
    assert!(out.css.contains("https://example.com/x.css"), "{}", out.css);
    assert_eq!(out.warnings.len(), 2, "{:?}", out.warnings);
}

#[test]
fn minify_shortens_values_and_output() {
    let out = Processor::new()
        .use_plugin(MinifyPlugin::new())
        .process("/* gone */ .a { color: #ffffff; margin: 0px 0px 0px 0px; opacity: 0.5; font-weight: bold; width: calc(100% - 0px); } .empty {}")
        .unwrap();
    assert_eq!(
        out.css,
        ".a{color:#fff;margin:0;opacity:.5;font-weight:700;width:calc(100% - 0px)}"
    );
}

#[test]
fn custom_plugins_run_in_order() {
    let rename = plugin_fn("rename", |sheet, _ctx| {
        sheet.walk_declarations_mut(&mut |decl| {
            if decl.prop == "colour" {
                decl.prop = "color".to_string();
            }
        });
        Ok(())
    });
    let out = Processor::new()
        .use_plugin(rename)
        .minify(true)
        .process(".a { colour: red; }")
        .unwrap();
    assert_eq!(out.css, ".a{color:red}");
}

#[test]
fn preset_combines_the_common_transforms() {
    let css = "@custom-media --small (max-width: 600px); :root { --brand: red; } .card { color: var(--brand); user-select: none; &:hover { color: blue; } @media (--small) { display: none; } }";
    let out = Processor::preset().process(css).unwrap();
    assert!(out.css.contains(".card:hover"), "{}", out.css);
    assert!(out.css.contains("-webkit-user-select"), "{}", out.css);
    assert!(out.css.contains("@media (max-width: 600px)"), "{}", out.css);
    assert!(out.warnings.is_empty(), "{:?}", out.warnings);
}

#[test]
fn minify_leaves_literals_math_and_separators_intact() {
    for (input, expected) in [
        (
            "a{content:\"white 0.5 0px #aabbcc\"}",
            "a{content:\"white 0.5 0px #aabbcc\"}",
        ),
        (
            "a{background:url(img-0.5.png) white}",
            "a{background:url(img-0.5.png) #fff}",
        ),
        ("a{width:calc(100% - 0px)}", "a{width:calc(100% - 0px)}"),
        ("a{--gap:0px}", "a{--gap:0px}"),
        ("a{margin:var(--x) 0px}", "a{margin:var(--x) 0}"),
    ] {
        let output = rediv_postcss::Processor::new()
            .use_plugin(rediv_postcss::MinifyPlugin::new())
            .process(input)
            .expect("valid css");
        assert_eq!(output.css, expected, "{input}");
    }
}
