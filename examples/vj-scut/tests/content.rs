//! Native tests for the VJ Scut portfolio content and generated CSS.
//! The browser side is compile-checked for wasm32; these tests pin the
//! credits, links and crate-generated styles on any target.

use vj_scut_portfolio::content::{CREDITS, SERVICES, SPOTIFY_URL, credits_for};
use vj_scut_portfolio::style::{UTILITY_CLASSES, generated_css};

#[test]
fn credits_keep_the_supplied_links() {
    let names: Vec<&str> = CREDITS.iter().map(|credit| credit.name).collect();
    assert_eq!(names, ["JaeBae", "tspyummy", "VJ Scut"]);
    assert_eq!(
        CREDITS[0].url,
        "https://open.spotify.com/artist/6rX19nMdg5l33dfSFK62KN"
    );
    assert_eq!(CREDITS[0].stat, Some("149~"));
    assert_eq!(CREDITS[1].url, "https://www.youtube.com/@tspyummy");
    assert_eq!(
        SPOTIFY_URL,
        "https://open.spotify.com/artist/4D6XiqkrVUXPN6aZKItmm1"
    );
}

#[test]
fn platform_filter_selects_the_right_credits() {
    assert_eq!(credits_for("all").len(), 3);
    assert_eq!(credits_for("spotify").len(), 2);
    let youtube = credits_for("youtube");
    assert_eq!(youtube.len(), 1);
    assert_eq!(youtube[0].name, "tspyummy");
    assert!(credits_for("unknown").is_empty());
}

#[test]
fn services_are_mixing_mastering_and_engineering() {
    let titles: Vec<&str> = SERVICES.iter().map(|service| service.title).collect();
    assert_eq!(titles, ["Mixing", "Mastering", "Audio engineering"]);
}

#[test]
fn generated_css_comes_from_the_crates() {
    let css = generated_css();
    // rediv-ui theme tokens with the acid-lime primary.
    assert!(css.contains("--rediv-color-primary: #c8ff2e;"), "{css}");
    // rediv-tailwind utilities, all of them known to the generator.
    let utilities = rediv_sdk::prelude::tailwind::generate(UTILITY_CLASSES.iter().copied());
    assert!(utilities.unknown.is_empty(), "{:?}", utilities.unknown);
    assert!(css.contains(".flex"), "{css}");
    // rediv-animation keyframes used by the waveform and marquee.
    assert!(css.contains("@keyframes vj-eq"), "{css}");
    assert!(css.contains("@keyframes vj-marquee"), "{css}");
    assert!(css.contains("@keyframes vj-rise"), "{css}");
}

#[test]
fn lucide_icons_render_as_svg() {
    let svg = rediv_sdk::prelude::icons::icons::AUDIO_WAVEFORM
        .svg(rediv_sdk::prelude::icons::IconProps::new().size(24));
    assert!(svg.contains("viewBox=\"0 0 24 24\""), "{svg}");
}
