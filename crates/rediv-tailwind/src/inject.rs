//! Runtime stylesheet injection through the Rediv runtime (wasm32).

use crate::css::{Generated, generate_from_source, generate_with};
use crate::theme::Theme;

/// Generate CSS for `classes` and inject it into the document as
/// `<style id="rediv-tailwind">`, replacing any previous injection.
///
/// Returns the generation result so unknown classes can be logged.
pub fn install<'a>(classes: impl IntoIterator<Item = &'a str>) -> Result<Generated, String> {
    install_with(&Theme::default(), classes)
}

/// [`install`] with a custom [`Theme`].
pub fn install_with<'a>(
    theme: &Theme,
    classes: impl IntoIterator<Item = &'a str>,
) -> Result<Generated, String> {
    let generated = generate_with(theme, classes);
    rediv::runtime::css::inject_style("rediv-tailwind", &generated.css)
        .map_err(|_| "failed to inject the rediv-tailwind stylesheet".to_string())?;
    Ok(generated)
}

/// Scan source text (`.rsx`/`.rs`/`.html`) for utility classes, generate
/// CSS for the ones found and inject it. Handy in development; for
/// production, generating at build time ships less code.
pub fn install_from_source(source: &str) -> Result<String, String> {
    let css = generate_from_source(&Theme::default(), source);
    rediv::runtime::css::inject_style("rediv-tailwind", &css)
        .map_err(|_| "failed to inject the rediv-tailwind stylesheet".to_string())?;
    Ok(css)
}
