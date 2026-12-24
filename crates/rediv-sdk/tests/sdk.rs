//! SDK catalogue and re-export tests.

use rediv_sdk::prelude::*;

#[test]
fn catalogue_lists_every_module_once() {
    let modules = rediv_sdk::modules();
    assert_eq!(modules.len(), 13);
    let mut features: Vec<_> = modules.iter().map(|m| m.feature).collect();
    features.sort_unstable();
    features.dedup();
    assert_eq!(features.len(), 13, "feature names must be unique");
}

#[cfg(feature = "app")]
#[test]
fn app_preset_enables_the_application_modules() {
    for feature in [
        "core",
        "ui",
        "router",
        "state",
        "form",
        "fetch",
        "icons",
        "tailwind",
        "animation",
    ] {
        assert!(has_module(feature), "{feature} should be in the app preset");
    }
    assert!(!has_module("i18n"));
}

#[cfg(all(feature = "core", feature = "ui", feature = "icons"))]
#[test]
fn modules_render_through_the_sdk() {
    let button = ui::Button::new("Save");
    assert!(button.to_html().contains("Save"));

    let icon = icons::icons::CHECK.svg(icons::IconProps::new().size(16));
    assert!(icon.starts_with("<svg"));

    assert_eq!(slugify("Full SDK"), "full-sdk");
}

#[test]
fn version_is_the_package_version() {
    assert_eq!(VERSION, env!("CARGO_PKG_VERSION"));
    assert!(!VERSION.is_empty());
}
