use rediv_sass::{Compiler, Style, compile};

fn css(scss: &str) -> String {
    compile(scss).unwrap().css
}

#[test]
fn variables_arithmetic_and_units() {
    let out = css("$pad: 8px; .a { padding: $pad * 2; margin: $pad / 2; width: 100% - 10%; }");
    assert!(out.contains("padding: 16px"), "{out}");
    assert!(out.contains("margin: 4px"), "{out}");
    assert!(out.contains("width: 90%"), "{out}");
    assert!(compile(".a { width: 1px + 1em; }").is_err());
    assert!(compile(".a { color: $nope; }").is_err());
}

#[test]
fn default_and_global_flags() {
    let out =
        css("$x: red; $x: blue !default; .a { $y: green !global; color: $x; } .b { color: $y; }");
    assert!(out.contains("color: red"), "{out}");
    assert!(out.contains(".b {\n  color: green;"), "{out}");
}

#[test]
fn nesting_parent_selector_and_lists() {
    let out = css(
        ".btn { color: white; &-primary { background: blue; } &:hover, &:focus { color: red; } .icon { width: 1em; } }",
    );
    assert!(out.contains(".btn-primary"), "{out}");
    assert!(out.contains(".btn:hover, .btn:focus"), "{out}");
    assert!(out.contains(".btn .icon"), "{out}");
}

#[test]
fn mixins_with_defaults_content_and_kwargs() {
    let scss = "@mixin button($bg, $pad: 8px) { background: $bg; padding: $pad; @content; } .a { @include button(blue, $pad: 4px) { color: white; } }";
    let out = css(scss);
    assert!(out.contains("background: blue"), "{out}");
    assert!(out.contains("padding: 4px"), "{out}");
    assert!(out.contains("color: white"), "{out}");
}

#[test]
fn functions_and_control_flow() {
    let scss = "@function double($n) { @return $n * 2; } .a { width: double(21px); } @for $i from 1 through 3 { .m-#{$i} { margin: $i * 4px; } }";
    let out = css(scss);
    assert!(out.contains("width: 42px"), "{out}");
    assert!(out.contains(".m-2 {\n  margin: 8px;"), "{out}");

    let out =
        css("$theme: dark; .a { @if $theme == dark { color: white; } @else { color: black; } }");
    assert!(out.contains("color: white"), "{out}");
    assert!(!out.contains("black"), "{out}");
}

#[test]
fn each_over_maps_and_lists() {
    let scss = "$sizes: (sm: 4px, lg: 16px); @each $name, $size in $sizes { .pad-#{$name} { padding: $size; } }";
    let out = css(scss);
    assert!(out.contains(".pad-sm {\n  padding: 4px;"), "{out}");
    assert!(out.contains(".pad-lg {\n  padding: 16px;"), "{out}");
}

#[test]
fn colour_functions() {
    let out = css(
        ".a { color: lighten(#000000, 50%); background: mix(red, blue); border-color: rgba(red, 0.5); }",
    );
    assert!(out.contains("color: gray"), "{out}");
    assert!(out.contains("background: purple"), "{out}");
    assert!(out.contains("border-color: rgba(255, 0, 0, 0.5)"), "{out}");
}

#[test]
fn interpolation_and_plain_css_passthrough() {
    let out = css(
        "$name: hero; $gap: 16px; .#{$name} { width: calc(100% - $gap); transform: translate(-50%, -50%); font: 12px/1.5 sans-serif; }",
    );
    assert!(out.contains(".hero {"), "{out}");
    assert!(out.contains("width: calc(100% - 16px)"), "{out}");
    assert!(out.contains("transform: translate(-50%, -50%)"), "{out}");
    assert!(out.contains("font: 12px/1.5 sans-serif"), "{out}");
}

#[test]
fn media_bubbling_and_merging() {
    let out = css(
        "$bp: 600px; .a { color: red; @media (min-width: $bp) { color: blue; @media (orientation: landscape) { color: green; } } }",
    );
    assert!(
        out.contains("@media (min-width: 600px) {\n  .a {\n    color: blue;"),
        "{out}"
    );
    assert!(
        out.contains("@media (min-width: 600px) and (orientation: landscape)"),
        "{out}"
    );
}

#[test]
fn extend_and_placeholders() {
    let out = css(
        "%button { padding: 8px; } .btn { @extend %button; color: white; } .link { @extend .btn; }",
    );
    assert!(out.contains(".btn, .link {\n  padding: 8px;"), "{out}");
    assert!(!out.contains('%'), "{out}");
    assert!(compile(".a { @extend .missing; }").is_err());
    assert!(compile(".a { @extend .missing !optional; color: red; }").is_ok());
}

#[test]
fn import_partials() {
    let out = Compiler::new()
        .add_source("theme/_colors.scss", "$brand: red;")
        .entry("theme/main.scss")
        .compile("@import \"colors\"; .a { color: $brand; } @import \"print.css\";")
        .unwrap();
    assert!(out.css.contains("color: red"), "{}", out.css);
    assert!(out.css.contains("@import \"print.css\";"), "{}", out.css);
}

#[test]
fn use_modules_namespaces_and_configuration() {
    let compiler = Compiler::new()
        .add_source(
            "lib/_theme.scss",
            "$brand: red !default; @mixin chip { background: $brand; } .theme { color: $brand; }",
        )
        .entry("main.scss");
    let out = compiler
        .compile("@use \"lib/theme\" with ($brand: blue); .a { color: theme.$brand; @include theme.chip; }")
        .unwrap();
    assert!(out.css.contains(".theme {\n  color: blue;"), "{}", out.css);
    assert!(out.css.contains("background: blue"), "{}", out.css);
    // Module CSS is emitted once even when used twice.
    let out = compiler
        .compile("@use \"lib/theme\"; @use \"lib/theme\" as t2; .a { color: t2.$brand; }")
        .unwrap();
    assert_eq!(out.css.matches(".theme {").count(), 1, "{}", out.css);
}

#[test]
fn use_as_star() {
    let out = Compiler::new()
        .add_source("_vars.scss", "$gap: 12px;")
        .compile("@use \"vars\" as *; .a { margin: $gap; }")
        .unwrap();
    assert!(out.css.contains("margin: 12px"), "{}", out.css);
}

#[test]
fn nested_properties_and_comments() {
    let out = css("// gone\n/* kept */\n.a { font: { family: sans-serif; size: 14px; } }");
    assert!(!out.contains("gone"), "{out}");
    assert!(out.contains("/* kept */"), "{out}");
    assert!(out.contains("font-family: sans-serif"), "{out}");
    assert!(out.contains("font-size: 14px"), "{out}");
}

#[test]
fn maps_lists_and_builtins() {
    let scss = "$m: (a: 1, b: 2); .x { width: map-get($m, b) * 10px; z-index: length(1 2 3); content: to-upper-case(hi); }";
    let out = css(scss);
    assert!(out.contains("width: 20px"), "{out}");
    assert!(out.contains("z-index: 3"), "{out}");
    assert!(out.contains("content: HI"), "{out}");
}

#[test]
fn compressed_style_and_warnings() {
    let out = Compiler::new()
        .style(Style::Compressed)
        .compile("@warn \"careful\"; .a { color: #ffffff; margin: 0px; }")
        .unwrap();
    assert_eq!(out.css, ".a{color:#fff;margin:0}");
    assert_eq!(out.warnings.len(), 1);
    assert!(compile("@error \"boom\";").is_err());
}

#[test]
fn keyframes_and_font_face_pass_through() {
    let out = css(
        "@keyframes spin { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }",
    );
    assert!(out.contains("@keyframes spin {"), "{out}");
    assert!(
        out.contains("from {\n    transform: rotate(0deg);"),
        "{out}"
    );
}

#[test]
fn runaway_recursion_is_an_error_not_a_stack_overflow() {
    for source in [
        "@function f($n) { @return f($n); } a { b: f(1); }",
        "@mixin m { @include m; } a { @include m; }",
    ] {
        let error = rediv_sass::compile(source).expect_err("recursion must fail");
        assert!(error.to_string().contains("recursion too deep"), "{error}");
    }
}

#[test]
fn string_functions_count_characters() {
    let css = rediv_sass::compile(
        "a { b: str-slice('čeština', 1, 3); c: str-slice(abcd, -2); \
         d: str-insert('abcd', 'X', -1); e: str-index('čeština', 'št'); }",
    )
    .expect("valid scss")
    .css;
    for expected in ["b: \"češ\";", "c: cd;", "d: \"abcdX\";", "e: 3;"] {
        assert!(css.contains(expected), "{expected} missing from {css}");
    }
}

#[test]
fn absurdly_deep_nesting_is_an_error_not_a_stack_overflow() {
    let parens = format!("a {{ b: {}1{}; }}", "(".repeat(5000), ")".repeat(5000));
    let blocks = format!("{}b: 1;{}", "a {".repeat(5000), "}".repeat(5000));
    for source in [parens, blocks] {
        let error = rediv_sass::compile(&source).expect_err("nesting must fail");
        assert!(error.to_string().contains("nested too deeply"), "{error}");
    }
}
