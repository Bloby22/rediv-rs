use std::collections::HashSet;

use lucide_rediv::{IconProps, icons};

#[test]
fn every_icon_is_listed_once_with_a_kebab_case_name_and_shapes() {
    let mut names = HashSet::new();
    for icon in icons::ALL {
        assert!(names.insert(icon.name()), "duplicate icon {}", icon.name());
        assert!(
            icon.name()
                .chars()
                .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-'),
            "icon name is not kebab-case: {}",
            icon.name()
        );
        assert!(!icon.shapes().is_empty(), "{} has no shapes", icon.name());
    }
    assert_eq!(icons::ALL.len(), 2199, "the full Lucide set ships");
}

#[test]
fn every_icon_renders_a_complete_svg() {
    for icon in icons::ALL {
        let svg = icon.svg(IconProps::new());
        assert!(svg.starts_with("<svg "), "{}: {svg}", icon.name());
        assert!(svg.ends_with("</svg>"), "{}: {svg}", icon.name());
        assert!(svg.contains("viewBox=\"0 0 24 24\""), "{}", icon.name());
        assert!(svg.contains("stroke=\"currentColor\""), "{}", icon.name());
        assert!(
            svg.contains(&format!("class=\"lucide lucide-{}\"", icon.name())),
            "{}",
            icon.name()
        );
        assert!(svg.contains("aria-hidden=\"true\""), "{}", icon.name());
        assert_eq!(svg.matches("<svg").count(), 1, "{}", icon.name());
    }
}

#[test]
fn props_change_size_stroke_colour_and_class() {
    let svg = icons::CHECK.svg(
        IconProps::new()
            .size(16)
            .stroke_width(1.5)
            .color("#16a34a")
            .class("badge-icon"),
    );
    assert!(svg.contains("width=\"16\" height=\"16\""), "{svg}");
    assert!(svg.contains("stroke-width=\"1.5\""), "{svg}");
    assert!(svg.contains("stroke=\"#16a34a\""), "{svg}");
    assert!(
        svg.contains("class=\"lucide lucide-check badge-icon\""),
        "{svg}"
    );
}

#[test]
fn a_title_makes_the_icon_an_accessible_image() {
    let svg = icons::ARROW_RIGHT.svg(IconProps::new().title("Continue"));
    assert!(svg.contains("role=\"img\""), "{svg}");
    assert!(svg.contains("aria-label=\"Continue\""), "{svg}");
    assert!(svg.contains("<title>Continue</title>"), "{svg}");
    assert!(!svg.contains("aria-hidden"), "{svg}");
}

#[test]
fn titles_and_classes_are_escaped() {
    let svg = icons::X.svg(
        IconProps::new()
            .title("Close \"now\" <please> & go")
            .class("a\"b"),
    );
    assert!(
        svg.contains("aria-label=\"Close &quot;now&quot; &lt;please&gt; &amp; go\""),
        "{svg}"
    );
    assert!(
        svg.contains("<title>Close \"now\" &lt;please&gt; &amp; go</title>"),
        "{svg}"
    );
    assert!(svg.contains("lucide-x a&quot;b"), "{svg}");
}

#[test]
fn by_name_resolves_names_aliases_and_separators() {
    assert_eq!(icons::by_name("arrow-right"), Some(icons::ARROW_RIGHT));
    assert_eq!(icons::by_name("Arrow_Right"), Some(icons::ARROW_RIGHT));
    assert_eq!(icons::by_name(" arrow right "), Some(icons::ARROW_RIGHT));
    assert_eq!(icons::by_name("alert-circle"), Some(icons::CIRCLE_ALERT));
    assert_eq!(icons::by_name("trash"), Some(icons::TRASH_2));
    assert_eq!(icons::by_name("not-an-icon"), None);
    assert_eq!(icons::by_name(""), None);
    for icon in icons::ALL {
        assert_eq!(icons::by_name(icon.name()), Some(*icon));
    }
}

#[test]
fn inner_svg_has_only_the_shapes() {
    let inner = icons::PLUS.inner_svg();
    assert_eq!(inner, "<path d=\"M5 12h14\"/><path d=\"M12 5v14\"/>");
}
