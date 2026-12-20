use rediv_tailwind::{Classes, DarkMode, Theme, cx, generate, generate_from_source, generate_with};

#[test]
fn later_classes_win_conflicts() {
    let classes = Classes::new().add("p-2 bg-red-500").add("p-4");
    assert_eq!(classes.to_string(), "bg-red-500 p-4");
    let classes = cx!("text-sm text-red-500", "text-lg");
    assert_eq!(classes.to_string(), "text-red-500 text-lg");
    let classes = cx!("border border-red-500", "border-2 border-blue-500");
    assert_eq!(classes.to_string(), "border-2 border-blue-500");
}

#[test]
fn broader_utilities_subsume_narrower_ones_added_before() {
    assert_eq!(cx!("px-2 py-1", "p-4").to_string(), "p-4");
    assert_eq!(cx!("p-4", "px-2").to_string(), "p-4 px-2");
    assert_eq!(cx!("w-4 h-4", "size-6").to_string(), "size-6");
    assert_eq!(cx!("top-0 left-0", "inset-0").to_string(), "inset-0");
}

#[test]
fn variants_conflict_only_with_themselves() {
    let classes = cx!("bg-red-500 hover:bg-red-600", "hover:bg-blue-600");
    assert_eq!(classes.to_string(), "bg-red-500 hover:bg-blue-600");
    let classes = cx!("p-2 md:p-4", "p-6");
    assert_eq!(classes.to_string(), "md:p-4 p-6");
}

#[test]
fn conditionals_options_and_custom_classes() {
    let classes = cx!("card flex", (false, "hidden"), Some("m-2"), None::<&str>);
    assert_eq!(classes.to_string(), "card flex m-2");
}

#[test]
fn generates_layout_spacing_and_colour_rules() {
    let sheet = generate(["flex items-center gap-4 p-6 bg-blue-600 text-white"]);
    assert!(sheet.unknown.is_empty(), "{:?}", sheet.unknown);
    assert!(sheet.css.contains(".flex{display:flex}"), "{}", sheet.css);
    assert!(sheet.css.contains(".gap-4{gap:1rem}"), "{}", sheet.css);
    assert!(sheet.css.contains(".p-6{padding:1.5rem}"), "{}", sheet.css);
    assert!(
        sheet.css.contains(".bg-blue-600{background-color:oklch("),
        "{}",
        sheet.css
    );
    assert!(
        sheet.css.contains(".text-white{color:#fff}"),
        "{}",
        sheet.css
    );
}

#[test]
fn generates_variants_opacity_negative_and_arbitrary_values() {
    let sheet =
        generate(["hover:bg-red-500/50 md:p-8 dark:bg-slate-900 -mt-4 w-[37px] p-4! w-1/2"]);
    assert!(sheet.unknown.is_empty(), "{:?}", sheet.unknown);
    assert!(
        sheet
            .css
            .contains(".hover\\:bg-red-500\\/50:hover{background-color:color-mix("),
        "{}",
        sheet.css
    );
    assert!(
        sheet
            .css
            .contains("@media (min-width: 48rem){.md\\:p-8{padding:2rem}}"),
        "{}",
        sheet.css
    );
    assert!(
        sheet.css.contains("@media (prefers-color-scheme: dark)"),
        "{}",
        sheet.css
    );
    assert!(
        sheet.css.contains(".-mt-4{margin-top:-1rem}"),
        "{}",
        sheet.css
    );
    assert!(
        sheet.css.contains(".w-\\[37px\\]{width:37px}"),
        "{}",
        sheet.css
    );
    assert!(
        sheet.css.contains(".p-4\\!{padding:1rem !important}"),
        "{}",
        sheet.css
    );
    assert!(sheet.css.contains(".w-1\\/2{width:50%}"), "{}", sheet.css);
}

#[test]
fn unknown_classes_are_reported_not_dropped() {
    let sheet = generate(["flex card bg-notacolor-500"]);
    assert!(sheet.css.contains(".flex{display:flex}"));
    assert_eq!(sheet.unknown, ["card", "bg-notacolor-500"]);
}

#[test]
fn duplicates_generate_one_rule() {
    let sheet = generate(["flex", "flex p-2", "p-2"]);
    assert_eq!(sheet.css.matches(".flex{").count(), 1);
    assert_eq!(sheet.css.matches(".p-2{").count(), 1);
}

#[test]
fn custom_theme_colours_breakpoints_and_dark_class() {
    let theme = Theme::new()
        .color("brand-500", "#7c3aed")
        .breakpoint("tablet", 48.0)
        .dark_mode(DarkMode::Class);
    let sheet = generate_with(&theme, ["bg-brand-500 tablet:p-8 dark:bg-slate-900"]);
    assert!(sheet.unknown.is_empty(), "{:?}", sheet.unknown);
    assert!(
        sheet.css.contains("background-color:#7c3aed"),
        "{}",
        sheet.css
    );
    assert!(
        sheet.css.contains("@media (min-width: 48rem)"),
        "{}",
        sheet.css
    );
    assert!(
        sheet.css.contains(".dark .dark\\:bg-slate-900"),
        "{}",
        sheet.css
    );
}

#[test]
fn source_scanning_picks_utilities_out_of_markup() {
    let source = r#"<div class="flex gap-2 unknown-thing"><span class="text-sm">Hi</span></div>"#;
    let css = generate_from_source(&Theme::default(), source);
    assert!(css.contains(".flex{display:flex}"), "{css}");
    assert!(css.contains(".gap-2{gap:0.5rem}"), "{css}");
    assert!(css.contains(".text-sm{font-size:0.875rem"), "{css}");
    assert!(!css.contains("unknown-thing"), "{css}");
}

#[test]
fn typography_borders_shadows_and_gradients() {
    let sheet = generate([
        "text-lg font-semibold leading-tight tracking-wide rounded-xl border-2 shadow-md",
        "bg-gradient-to-r from-blue-500 via-purple-500 to-pink-500",
    ]);
    assert!(sheet.unknown.is_empty(), "{:?}", sheet.unknown);
    assert!(
        sheet.css.contains("font-size:1.125rem;line-height:1.75rem"),
        "{}",
        sheet.css
    );
    assert!(sheet.css.contains("font-weight:600"), "{}", sheet.css);
    assert!(sheet.css.contains("border-radius:0.75rem"), "{}", sheet.css);
    assert!(sheet.css.contains("border-width:2px"), "{}", sheet.css);
    assert!(
        sheet.css.contains("linear-gradient(to right"),
        "{}",
        sheet.css
    );
    assert!(
        sheet.css.contains("--tw-gradient-from:oklch("),
        "{}",
        sheet.css
    );
}
