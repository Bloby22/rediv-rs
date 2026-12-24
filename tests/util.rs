//! Tests for the pure helpers in `rediv::util`.

use rediv::util::{clamp, classes, escape_html, pluralize, slugify, truncate_chars};

#[test]
fn classes_keeps_only_enabled_non_empty_names() {
    assert_eq!(
        classes([(true, "btn"), (false, "hidden"), (true, "  ")]),
        "btn"
    );
    assert_eq!(classes([(true, " a "), (true, "b")]), "a b");
    assert_eq!(classes([] as [(bool, &str); 0]), "");
}

#[test]
fn slugify_lowercases_and_dashes_separators() {
    assert_eq!(slugify("Hello, Rediv World!"), "hello-rediv-world");
    assert_eq!(slugify("  --Already--slugged--  "), "already-slugged");
    assert_eq!(slugify("version 0.2.0"), "version-0-2-0");
    assert_eq!(slugify("!!!"), "");
}

#[test]
fn slugify_transliterates_accented_latin_letters() {
    assert_eq!(slugify("Krásná neděle"), "krasna-nedele");
    assert_eq!(slugify("PŘÍLIŠ ŽLUŤOUČKÝ"), "prilis-zlutoucky");
    assert_eq!(slugify("Straße in Łódź"), "strasse-in-lodz");
    assert_eq!(slugify("Cre\u{0301}me"), "creme");
    assert_eq!(slugify("Привет"), "");
}

#[test]
fn escape_html_escapes_markup_and_quotes() {
    assert_eq!(
        escape_html("<b>\"Tom & Jerry's\"</b>"),
        "&lt;b&gt;&quot;Tom &amp; Jerry&#39;s&quot;&lt;/b&gt;"
    );
    assert_eq!(escape_html("plain text"), "plain text");
}

#[test]
fn truncate_chars_counts_characters_not_bytes() {
    assert_eq!(truncate_chars("krásná neděle", 6), "krásn…");
    assert_eq!(truncate_chars("short", 10), "short");
    assert_eq!(truncate_chars("exact", 5), "exact");
    assert_eq!(truncate_chars("anything", 0), "");
    assert_eq!(truncate_chars("anything", 1), "…");
}

#[test]
fn pluralize_picks_the_form_for_the_count() {
    assert_eq!(pluralize(1, "item", "items"), "item");
    assert_eq!(pluralize(0, "item", "items"), "items");
    assert_eq!(pluralize(5, "item", "items"), "items");
}

#[test]
fn clamp_keeps_the_value_inside_the_range() {
    assert_eq!(clamp(12, 0, 10), 10);
    assert_eq!(clamp(-3, 0, 10), 0);
    assert_eq!(clamp(5, 0, 10), 5);
    assert_eq!(clamp(5, 10, 0), 5);
}
