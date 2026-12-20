//! CSS number/duration formatting helpers (crate-private).

/// Format a number for CSS: rounded to 4 decimals, trailing zeros
/// trimmed, `-0` shown as `0`.
pub(crate) fn num(value: f64) -> String {
    if !value.is_finite() {
        return "0".to_string();
    }
    let rounded = (value * 10_000.0).round() / 10_000.0;
    if rounded == 0.0 {
        return "0".to_string();
    }
    let text = format!("{rounded:.4}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    text.to_string()
}

/// Format milliseconds as a CSS time: `300ms`, `1.5s`, `0ms`.
pub(crate) fn duration_ms(milliseconds: f64) -> String {
    if milliseconds >= 1000.0 {
        format!("{}s", num(milliseconds / 1000.0))
    } else {
        format!("{}ms", num(milliseconds))
    }
}

/// Format a `0.0..=1.0` offset as a CSS keyframe percentage: `50%`.
pub(crate) fn percent(offset: f64) -> String {
    format!("{}%", num(offset.clamp(0.0, 1.0) * 100.0))
}
