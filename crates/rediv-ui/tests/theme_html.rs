//! Theme tokens, color math, escaping and the ElementSpec renderer.

use rediv_ui::{
    COMPONENT_CSS, Color, ElementSpec, Mode, Theme, class_if, classes, escape_attr, escape_text,
    spacing, spacing_css,
};

#[test]
fn color_parses_short_and_long_hex() {
    assert_eq!(Color::from_hex("#f00"), Some(Color::rgb(255, 0, 0)));
    assert_eq!(
        Color::from_hex("2563EB"),
        Some(Color::rgb(0x25, 0x63, 0xeb))
    );
    assert_eq!(Color::from_hex("#12"), None);
    assert_eq!(Color::from_hex("#gggggg"), None);
    assert_eq!(Color::from_hex(""), None);
    assert_eq!(Color::rgb(0x25, 0x63, 0xeb).to_hex(), "#2563eb");
}

#[test]
fn contrast_ratio_matches_wcag_extremes() {
    assert!((Color::BLACK.contrast_ratio(Color::WHITE) - 21.0).abs() < 0.01);
    assert!((Color::WHITE.contrast_ratio(Color::WHITE) - 1.0).abs() < 0.001);
    // Symmetric.
    let blue = Color::from_hex("#2563eb").unwrap();
    assert!((blue.contrast_ratio(Color::WHITE) - Color::WHITE.contrast_ratio(blue)).abs() < 1e-9);
}

#[test]
fn readable_text_picks_the_contrasting_side() {
    assert_eq!(Color::BLACK.readable_text(), Color::WHITE);
    assert_eq!(Color::WHITE.readable_text(), Color::BLACK);
    assert_eq!(
        Color::from_hex("#2563eb").unwrap().readable_text(),
        Color::WHITE
    );
    assert_eq!(
        Color::from_hex("#f59e0b").unwrap().readable_text(),
        Color::BLACK
    );
}

#[test]
fn mix_blends_and_clamps() {
    assert_eq!(
        Color::BLACK.mix(Color::WHITE, 0.5),
        Color::rgb(128, 128, 128)
    );
    assert_eq!(Color::BLACK.mix(Color::WHITE, 2.0), Color::WHITE);
    assert_eq!(Color::BLACK.mix(Color::WHITE, -1.0), Color::BLACK);
}

#[test]
fn spacing_scale_steps() {
    assert_eq!(spacing(0), Some(0));
    assert_eq!(spacing(4), Some(12));
    assert_eq!(spacing(9), Some(64));
    assert_eq!(spacing(10), None);
    assert_eq!(spacing_css(6).as_deref(), Some("24px"));
    assert_eq!(spacing_css(99), None);
}

#[test]
fn light_theme_variables_target_root() {
    let css = Theme::light().css_variables();
    assert!(css.starts_with(":root {"));
    assert!(css.contains("--rediv-color-primary: #2563eb;"));
    assert!(css.contains("--rediv-color-background: #ffffff;"));
    assert!(css.contains("--rediv-space-4: 12px;"));
    assert!(css.contains("--rediv-radius-md: 8px;"));
    assert!(css.contains("--rediv-font-size-base: 16px;"));
}

#[test]
fn dark_theme_variables_target_data_theme() {
    let css = Theme::dark().css_variables();
    assert!(css.starts_with("[data-theme=\"dark\"] {"));
    assert!(css.contains("--rediv-color-background: #09090b;"));
    assert_eq!(Mode::Dark.as_str(), "dark");
    assert_eq!(Mode::Dark.toggled(), Mode::Light);
}

#[test]
fn with_primary_recomputes_on_primary() {
    let theme = Theme::light().with_primary(Color::from_hex("#facc15").unwrap());
    assert_eq!(theme.colors.primary.to_hex(), "#facc15");
    assert_eq!(theme.colors.on_primary, Color::BLACK);
}

#[test]
fn combined_stylesheet_has_both_schemes_and_components() {
    let css = Theme::combined_stylesheet();
    assert!(css.contains(":root {"));
    assert!(css.contains("[data-theme=\"dark\"] {"));
    assert!(css.contains(".btn-primary"));
    assert!(css.contains(".modal-backdrop"));
    // The component CSS only references variables, never raw palette hex.
    assert!(COMPONENT_CSS.contains("var(--rediv-color-primary)"));
}

#[test]
fn stylesheet_is_variables_plus_component_css() {
    let css = Theme::light().stylesheet();
    assert!(css.starts_with(":root {"));
    assert!(css.ends_with(COMPONENT_CSS));
}

#[test]
fn escaping_neutralizes_markup() {
    assert_eq!(
        escape_text("<script>alert('x' & \"y\")</script>"),
        "&lt;script&gt;alert('x' &amp; \"y\")&lt;/script&gt;"
    );
    assert_eq!(
        escape_attr("\" onmouseover=\"alert(1)"),
        "&quot; onmouseover=&quot;alert(1)"
    );
    assert_eq!(escape_attr("it's"), "it&#39;s");
}

#[test]
fn element_spec_renders_classes_attrs_and_children() {
    let spec = ElementSpec::new("div")
        .class("card card-elevated")
        .class("card") // duplicate ignored
        .attr("id", "main")
        .bool_attr("hidden", false)
        .child(ElementSpec::new("p").text("Hello & <welcome>"));
    assert_eq!(spec.class_string(), "card card-elevated");
    assert_eq!(
        spec.to_html(),
        "<div class=\"card card-elevated\" id=\"main\"><p>Hello &amp; &lt;welcome&gt;</p></div>"
    );
    assert_eq!(spec.attr_value("id"), Some(Some("main")));
    assert_eq!(spec.attr_value("hidden"), None);
    assert!(spec.has_class("card"));
}

#[test]
fn element_spec_attr_replaces_in_place_and_void_tags_close_themselves() {
    let mut spec = ElementSpec::new("input")
        .attr("value", "first")
        .attr("value", "second")
        .bool_attr("disabled", true)
        .text("ignored child of a void element");
    assert_eq!(spec.to_html(), "<input value=\"second\" disabled>");
    assert_eq!(spec.attr_value("disabled"), Some(None));
    spec.remove_attr("value");
    assert_eq!(spec.to_html(), "<input disabled>");
}

#[test]
fn classes_helper_joins_and_drops_empties() {
    assert_eq!(
        classes(&["btn", "", "  btn-lg  is-loading "]),
        "btn btn-lg is-loading"
    );
    assert_eq!(classes(&[]), "");
    assert_eq!(class_if(true, "is-on"), "is-on");
    assert_eq!(class_if(false, "is-on"), "");
}
