//! Generating a stylesheet from utility class names.
//!
//! This is a small, dependency-free subset of Tailwind CSS: it understands
//! the common layout, spacing, sizing, typography, colour, border, shadow
//! and effect utilities, stacked variants (`hover:`, `md:`, `dark:`, …),
//! negative values, opacity modifiers (`bg-red-500/50`), arbitrary values
//! (`w-[37px]`, `bg-[#bada55]`) and the important suffix (`p-4!`).
//! Classes it does not recognise are reported, never silently dropped, so
//! a typo shows up instead of a missing style.

use std::collections::BTreeSet;

use crate::classes::split_variants;
use crate::theme::{DarkMode, Theme};

/// The result of [`generate`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Generated {
    /// The stylesheet text, one rule per class, in input order.
    pub css: String,
    /// Classes that were not recognised as utilities.
    pub unknown: Vec<String>,
}

/// Generate CSS for `classes` (whitespace-separated strings, class
/// attributes, or anything iterable of them) with the default theme.
///
/// ```
/// use rediv_tailwind::generate;
///
/// let out = generate(["flex items-center gap-4", "hover:bg-red-500"]);
/// assert!(out.css.contains(".flex{display:flex}"));
/// assert!(out.css.contains(".hover\\:bg-red-500:hover"));
/// assert!(out.unknown.is_empty());
/// ```
pub fn generate<'a>(classes: impl IntoIterator<Item = &'a str>) -> Generated {
    generate_with(&Theme::default(), classes)
}

/// Generate CSS for `classes` with a custom [`Theme`].
pub fn generate_with<'a>(theme: &Theme, classes: impl IntoIterator<Item = &'a str>) -> Generated {
    let mut seen = BTreeSet::new();
    let mut css = String::new();
    let mut unknown = Vec::new();
    for chunk in classes {
        for class in chunk.split_whitespace() {
            if !seen.insert(class.to_string()) {
                continue;
            }
            match rule(theme, class) {
                Some(rule) => {
                    css.push_str(&rule);
                    css.push('\n');
                }
                None => unknown.push(class.to_string()),
            }
        }
    }
    Generated { css, unknown }
}

/// Extract candidate class names from source text (`.rsx`, `.rs`, `.html`)
/// and generate CSS for the ones that are utilities.
///
/// Every whitespace/quote-delimited token is tried; tokens that are not
/// utilities are ignored rather than reported, because source text is full
/// of words that were never meant to be classes.
pub fn generate_from_source(theme: &Theme, source: &str) -> String {
    let mut seen = BTreeSet::new();
    let mut css = String::new();
    for token in source.split(|ch: char| {
        ch.is_whitespace() || matches!(ch, '"' | '\'' | '`' | '<' | '>' | '=' | ';' | ',')
    }) {
        let token = token.trim_matches(|ch| matches!(ch, '(' | ')' | '{' | '}' | '[' | ']'));
        if token.is_empty() || !seen.insert(token.to_string()) {
            continue;
        }
        if let Some(rule) = rule(theme, token) {
            css.push_str(&rule);
            css.push('\n');
        }
    }
    css
}

/// One CSS rule for one class, or `None` if it is not a known utility.
fn rule(theme: &Theme, class: &str) -> Option<String> {
    let (variants, base) = split_variants(class);
    let (declarations, suffix) = declarations(theme, base)?;
    let mut selector = format!(".{}{}", escape_class(class), suffix);
    let mut media: Vec<String> = Vec::new();
    for variant in variants
        .trim_end_matches(':')
        .split(':')
        .filter(|v| !v.is_empty())
    {
        match variant {
            "hover" | "focus" | "active" | "disabled" | "visited" | "checked" | "focus-visible"
            | "focus-within" => selector.push_str(&format!(":{variant}")),
            "first" => selector.push_str(":first-child"),
            "last" => selector.push_str(":last-child"),
            "odd" => selector.push_str(":nth-child(odd)"),
            "even" => selector.push_str(":nth-child(even)"),
            "dark" => match theme.dark_mode {
                DarkMode::Media => media.push("(prefers-color-scheme: dark)".to_string()),
                DarkMode::Class => selector = format!(".dark {selector}"),
            },
            "motion-safe" => media.push("(prefers-reduced-motion: no-preference)".to_string()),
            "motion-reduce" => media.push("(prefers-reduced-motion: reduce)".to_string()),
            "print" => media.push("print".to_string()),
            name => {
                let width = theme.breakpoints.get(name)?;
                media.push(format!("(min-width: {}rem)", trim_num(*width)));
            }
        }
    }
    let mut out = format!("{selector}{{{declarations}}}");
    for condition in media.into_iter().rev() {
        out = format!("@media {condition}{{{out}}}");
    }
    Some(out)
}

/// Escape a class name for use in a CSS selector.
fn escape_class(class: &str) -> String {
    let mut out = String::with_capacity(class.len());
    for (index, ch) in class.char_indices() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
            if index == 0 && ch.is_ascii_digit() {
                out.push_str(&format!("\\3{} ", ch));
            } else {
                out.push(ch);
            }
        } else {
            out.push('\\');
            out.push(ch);
        }
    }
    out
}

/// Declarations for a base utility plus an optional selector suffix
/// (used by `space-x-*`/`space-y-*`, which style children).
fn declarations(theme: &Theme, base: &str) -> Option<(String, &'static str)> {
    let (base, important) = match base.strip_suffix('!') {
        Some(stripped) => (stripped, " !important"),
        None => (base, ""),
    };
    let (negative, base) = match base.strip_prefix('-') {
        Some(stripped) => (true, stripped),
        None => (false, base),
    };
    let decls = utility(theme, base, negative)?;
    if important.is_empty() {
        return Some(decls);
    }
    let (body, suffix) = decls;
    let body = body
        .split(';')
        .filter(|part| !part.is_empty())
        .map(|part| format!("{part}{important}"))
        .collect::<Vec<_>>()
        .join(";");
    Some((body, suffix))
}

fn d(body: impl Into<String>) -> Option<(String, &'static str)> {
    Some((body.into(), ""))
}

/// A spacing value: scale number, `px`, `auto`, fraction, or arbitrary.
fn spacing(theme: &Theme, value: &str, negative: bool) -> Option<String> {
    if let Some(arbitrary) = arbitrary(value) {
        return Some(if negative {
            format!("calc({arbitrary} * -1)")
        } else {
            arbitrary
        });
    }
    if value == "px" {
        return Some(if negative { "-1px" } else { "1px" }.to_string());
    }
    if value == "auto" {
        return (!negative).then(|| "auto".to_string());
    }
    if value == "full" {
        return Some(if negative { "-100%" } else { "100%" }.to_string());
    }
    if let Some((num, den)) = value.split_once('/') {
        let num: f64 = num.parse().ok()?;
        let den: f64 = den.parse().ok()?;
        if den == 0.0 {
            return None;
        }
        let percent = num / den * 100.0;
        return Some(format!(
            "{}{}%",
            if negative { "-" } else { "" },
            trim_num(percent)
        ));
    }
    let steps: f64 = value.parse().ok()?;
    let rem = steps * theme.spacing_rem;
    Some(format!(
        "{}{}rem",
        if negative && rem != 0.0 { "-" } else { "" },
        trim_num(rem)
    ))
}

/// `[37px]` → `37px`, underscores become spaces.
fn arbitrary(value: &str) -> Option<String> {
    let inner = value.strip_prefix('[')?.strip_suffix(']')?;
    if inner.is_empty() {
        return None;
    }
    Some(inner.replace('_', " "))
}

/// A colour value with optional `/opacity` modifier.
fn color(theme: &Theme, value: &str) -> Option<String> {
    if let Some(arbitrary) = arbitrary(value) {
        return Some(arbitrary);
    }
    let (name, opacity) = match value.rsplit_once('/') {
        Some((name, opacity)) if opacity.chars().all(|ch| ch.is_ascii_digit()) => {
            (name, Some(opacity.parse::<f64>().ok()? / 100.0))
        }
        _ => (value, None),
    };
    let resolved = theme.resolve_color(name)?;
    Some(match opacity {
        Some(alpha) if resolved != "transparent" => {
            format!(
                "color-mix(in oklab, {resolved} {}%, transparent)",
                trim_num(alpha * 100.0)
            )
        }
        _ => resolved,
    })
}

fn trim_num(value: f64) -> String {
    if value == value.trunc() {
        format!("{}", value as i64)
    } else {
        let text = format!("{value:.6}");
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// The utility table. Returns declarations and a selector suffix.
fn utility(theme: &Theme, base: &str, negative: bool) -> Option<(String, &'static str)> {
    // Exact-name utilities.
    let exact = match base {
        "block" => "display:block",
        "inline-block" => "display:inline-block",
        "inline" => "display:inline",
        "flex" => "display:flex",
        "inline-flex" => "display:inline-flex",
        "grid" => "display:grid",
        "inline-grid" => "display:inline-grid",
        "hidden" => "display:none",
        "contents" => "display:contents",
        "table" => "display:table",
        "list-item" => "display:list-item",
        "flow-root" => "display:flow-root",
        "static" => "position:static",
        "fixed" => "position:fixed",
        "absolute" => "position:absolute",
        "relative" => "position:relative",
        "sticky" => "position:sticky",
        "visible" => "visibility:visible",
        "invisible" => "visibility:hidden",
        "collapse" => "visibility:collapse",
        "flex-row" => "flex-direction:row",
        "flex-row-reverse" => "flex-direction:row-reverse",
        "flex-col" => "flex-direction:column",
        "flex-col-reverse" => "flex-direction:column-reverse",
        "flex-wrap" => "flex-wrap:wrap",
        "flex-wrap-reverse" => "flex-wrap:wrap-reverse",
        "flex-nowrap" => "flex-wrap:nowrap",
        "flex-1" => "flex:1 1 0%",
        "flex-auto" => "flex:1 1 auto",
        "flex-initial" => "flex:0 1 auto",
        "flex-none" => "flex:none",
        "grow" => "flex-grow:1",
        "grow-0" => "flex-grow:0",
        "shrink" => "flex-shrink:1",
        "shrink-0" => "flex-shrink:0",
        "italic" => "font-style:italic",
        "not-italic" => "font-style:normal",
        "uppercase" => "text-transform:uppercase",
        "lowercase" => "text-transform:lowercase",
        "capitalize" => "text-transform:capitalize",
        "normal-case" => "text-transform:none",
        "underline" => "text-decoration-line:underline",
        "overline" => "text-decoration-line:overline",
        "line-through" => "text-decoration-line:line-through",
        "no-underline" => "text-decoration-line:none",
        "antialiased" => "-webkit-font-smoothing:antialiased;-moz-osx-font-smoothing:grayscale",
        "subpixel-antialiased" => "-webkit-font-smoothing:auto;-moz-osx-font-smoothing:auto",
        "truncate" => "overflow:hidden;text-overflow:ellipsis;white-space:nowrap",
        "text-ellipsis" => "text-overflow:ellipsis",
        "text-clip" => "text-overflow:clip",
        "sr-only" => {
            "position:absolute;width:1px;height:1px;padding:0;margin:-1px;overflow:hidden;clip:rect(0,0,0,0);white-space:nowrap;border-width:0"
        }
        "not-sr-only" => {
            "position:static;width:auto;height:auto;padding:0;margin:0;overflow:visible;clip:auto;white-space:normal"
        }
        "border" => "border-width:1px",
        "rounded" => "border-radius:0.25rem",
        "shadow" => "box-shadow:0 1px 3px 0 rgb(0 0 0 / 0.1),0 1px 2px -1px rgb(0 0 0 / 0.1)",
        "ring" => "box-shadow:0 0 0 1px currentColor",
        "outline-none" => "outline:2px solid transparent;outline-offset:2px",
        "transition" => {
            "transition-property:color,background-color,border-color,opacity,box-shadow,transform;transition-duration:150ms;transition-timing-function:cubic-bezier(0.4,0,0.2,1)"
        }
        "transition-all" => {
            "transition-property:all;transition-duration:150ms;transition-timing-function:cubic-bezier(0.4,0,0.2,1)"
        }
        "transition-colors" => {
            "transition-property:color,background-color,border-color;transition-duration:150ms;transition-timing-function:cubic-bezier(0.4,0,0.2,1)"
        }
        "transition-opacity" => {
            "transition-property:opacity;transition-duration:150ms;transition-timing-function:cubic-bezier(0.4,0,0.2,1)"
        }
        "transition-shadow" => {
            "transition-property:box-shadow;transition-duration:150ms;transition-timing-function:cubic-bezier(0.4,0,0.2,1)"
        }
        "transition-transform" => {
            "transition-property:transform;transition-duration:150ms;transition-timing-function:cubic-bezier(0.4,0,0.2,1)"
        }
        "transition-none" => "transition-property:none",
        "container" => "width:100%",
        "resize" => "resize:both",
        "resize-x" => "resize:horizontal",
        "resize-y" => "resize:vertical",
        "resize-none" => "resize:none",
        _ => "",
    };
    if !exact.is_empty() {
        return d(exact);
    }

    // Spacing-driven box utilities.
    const BOX: &[(&str, &[&str])] = &[
        ("inset-x-", &["left", "right"]),
        ("inset-y-", &["top", "bottom"]),
        ("inset-", &["top", "right", "bottom", "left"]),
        ("top-", &["top"]),
        ("right-", &["right"]),
        ("bottom-", &["bottom"]),
        ("left-", &["left"]),
        ("gap-x-", &["column-gap"]),
        ("gap-y-", &["row-gap"]),
        ("gap-", &["gap"]),
        ("px-", &["padding-left", "padding-right"]),
        ("py-", &["padding-top", "padding-bottom"]),
        ("pt-", &["padding-top"]),
        ("pr-", &["padding-right"]),
        ("pb-", &["padding-bottom"]),
        ("pl-", &["padding-left"]),
        ("ps-", &["padding-inline-start"]),
        ("pe-", &["padding-inline-end"]),
        ("p-", &["padding"]),
        ("mx-", &["margin-left", "margin-right"]),
        ("my-", &["margin-top", "margin-bottom"]),
        ("mt-", &["margin-top"]),
        ("mr-", &["margin-right"]),
        ("mb-", &["margin-bottom"]),
        ("ml-", &["margin-left"]),
        ("ms-", &["margin-inline-start"]),
        ("me-", &["margin-inline-end"]),
        ("m-", &["margin"]),
        ("basis-", &["flex-basis"]),
        ("indent-", &["text-indent"]),
    ];
    for (prefix, properties) in BOX {
        if let Some(value) = base.strip_prefix(prefix) {
            let value = spacing(theme, value, negative)?;
            return d(properties
                .iter()
                .map(|property| format!("{property}:{value}"))
                .collect::<Vec<_>>()
                .join(";"));
        }
    }
    if let Some(value) = base.strip_prefix("space-x-") {
        let value = spacing(theme, value, negative)?;
        return Some((
            format!("margin-inline-start:{value}"),
            " > :not([hidden]) ~ :not([hidden])",
        ));
    }
    if let Some(value) = base.strip_prefix("space-y-") {
        let value = spacing(theme, value, negative)?;
        return Some((
            format!("margin-top:{value}"),
            " > :not([hidden]) ~ :not([hidden])",
        ));
    }

    // Sizing.
    for (prefix, property) in [
        ("min-w-", "min-width"),
        ("max-w-", "max-width"),
        ("min-h-", "min-height"),
        ("max-h-", "max-height"),
        ("size-", "size"),
        ("w-", "width"),
        ("h-", "height"),
    ] {
        if let Some(value) = base.strip_prefix(prefix) {
            let resolved = match value {
                "screen" if property.contains("width") || property == "size" => "100vw".to_string(),
                "screen" => "100vh".to_string(),
                "svw" => "100svw".to_string(),
                "svh" => "100svh".to_string(),
                "dvw" => "100dvw".to_string(),
                "dvh" => "100dvh".to_string(),
                "min" => "min-content".to_string(),
                "max" => "max-content".to_string(),
                "fit" => "fit-content".to_string(),
                "none" if property.starts_with("max") => "none".to_string(),
                "xs" if property == "max-width" => "20rem".to_string(),
                "sm" if property == "max-width" => "24rem".to_string(),
                "md" if property == "max-width" => "28rem".to_string(),
                "lg" if property == "max-width" => "32rem".to_string(),
                "xl" if property == "max-width" => "36rem".to_string(),
                "2xl" if property == "max-width" => "42rem".to_string(),
                "3xl" if property == "max-width" => "48rem".to_string(),
                "4xl" if property == "max-width" => "56rem".to_string(),
                "5xl" if property == "max-width" => "64rem".to_string(),
                "6xl" if property == "max-width" => "72rem".to_string(),
                "7xl" if property == "max-width" => "80rem".to_string(),
                "prose" if property == "max-width" => "65ch".to_string(),
                _ => spacing(theme, value, false)?,
            };
            return d(if property == "size" {
                format!("width:{resolved};height:{resolved}")
            } else {
                format!("{property}:{resolved}")
            });
        }
    }

    // Flex and grid alignment.
    for (prefix, property, values) in [
        (
            "items-",
            "align-items",
            &[
                ("start", "flex-start"),
                ("end", "flex-end"),
                ("center", "center"),
                ("baseline", "baseline"),
                ("stretch", "stretch"),
            ][..],
        ),
        (
            "justify-",
            "justify-content",
            &[
                ("start", "flex-start"),
                ("end", "flex-end"),
                ("center", "center"),
                ("between", "space-between"),
                ("around", "space-around"),
                ("evenly", "space-evenly"),
                ("normal", "normal"),
                ("stretch", "stretch"),
            ][..],
        ),
        (
            "content-",
            "align-content",
            &[
                ("start", "flex-start"),
                ("end", "flex-end"),
                ("center", "center"),
                ("between", "space-between"),
                ("around", "space-around"),
                ("evenly", "space-evenly"),
                ("normal", "normal"),
                ("stretch", "stretch"),
            ][..],
        ),
        (
            "self-",
            "align-self",
            &[
                ("auto", "auto"),
                ("start", "flex-start"),
                ("end", "flex-end"),
                ("center", "center"),
                ("baseline", "baseline"),
                ("stretch", "stretch"),
            ][..],
        ),
    ] {
        if let Some(value) = base.strip_prefix(prefix) {
            let resolved = values
                .iter()
                .find(|(name, _)| *name == value)
                .map(|(_, css)| *css)
                .or_else(|| arbitrary(value).map(|_| ""))?;
            if resolved.is_empty() {
                return d(format!("{property}:{}", arbitrary(value).unwrap()));
            }
            return d(format!("{property}:{resolved}"));
        }
    }
    if let Some(value) = base.strip_prefix("grid-cols-") {
        return d(if value == "none" {
            "grid-template-columns:none".to_string()
        } else if let Some(arbitrary) = arbitrary(value) {
            format!("grid-template-columns:{arbitrary}")
        } else {
            let count: u32 = value.parse().ok()?;
            format!("grid-template-columns:repeat({count},minmax(0,1fr))")
        });
    }
    if let Some(value) = base.strip_prefix("grid-rows-") {
        return d(if value == "none" {
            "grid-template-rows:none".to_string()
        } else if let Some(arbitrary) = arbitrary(value) {
            format!("grid-template-rows:{arbitrary}")
        } else {
            let count: u32 = value.parse().ok()?;
            format!("grid-template-rows:repeat({count},minmax(0,1fr))")
        });
    }
    if let Some(value) = base.strip_prefix("col-span-") {
        return d(if value == "full" {
            "grid-column:1 / -1".to_string()
        } else {
            let count: u32 = value.parse().ok()?;
            format!("grid-column:span {count} / span {count}")
        });
    }
    if let Some(value) = base.strip_prefix("row-span-") {
        return d(if value == "full" {
            "grid-row:1 / -1".to_string()
        } else {
            let count: u32 = value.parse().ok()?;
            format!("grid-row:span {count} / span {count}")
        });
    }
    if let Some(value) = base.strip_prefix("order-") {
        let resolved = match value {
            "first" => "-9999".to_string(),
            "last" => "9999".to_string(),
            "none" => "0".to_string(),
            _ => {
                let count: i64 = value.parse().ok()?;
                format!("{}", if negative { -count } else { count })
            }
        };
        return d(format!("order:{resolved}"));
    }
    if let Some(value) = base.strip_prefix("z-") {
        let resolved = if value == "auto" {
            "auto".to_string()
        } else {
            let count: i64 = value.parse().ok()?;
            format!("{}", if negative { -count } else { count })
        };
        return d(format!("z-index:{resolved}"));
    }

    // Typography.
    if let Some(value) = base.strip_prefix("text-") {
        let size = match value {
            "xs" => Some(("0.75rem", "1rem")),
            "sm" => Some(("0.875rem", "1.25rem")),
            "base" => Some(("1rem", "1.5rem")),
            "lg" => Some(("1.125rem", "1.75rem")),
            "xl" => Some(("1.25rem", "1.75rem")),
            "2xl" => Some(("1.5rem", "2rem")),
            "3xl" => Some(("1.875rem", "2.25rem")),
            "4xl" => Some(("2.25rem", "2.5rem")),
            "5xl" => Some(("3rem", "1")),
            "6xl" => Some(("3.75rem", "1")),
            "7xl" => Some(("4.5rem", "1")),
            "8xl" => Some(("6rem", "1")),
            "9xl" => Some(("8rem", "1")),
            _ => None,
        };
        if let Some((font_size, line_height)) = size {
            return d(format!("font-size:{font_size};line-height:{line_height}"));
        }
        match value {
            "left" | "center" | "right" | "justify" | "start" | "end" => {
                return d(format!("text-align:{value}"));
            }
            "wrap" => return d("text-wrap:wrap"),
            "nowrap" => return d("text-wrap:nowrap"),
            "balance" => return d("text-wrap:balance"),
            "pretty" => return d("text-wrap:pretty"),
            _ => {}
        }
        if let Some(arbitrary) = arbitrary(value) {
            let property = if arbitrary
                .chars()
                .next()
                .is_some_and(|ch| ch.is_ascii_digit())
            {
                "font-size"
            } else {
                "color"
            };
            return d(format!("{property}:{arbitrary}"));
        }
        return d(format!("color:{}", color(theme, value)?));
    }
    if let Some(value) = base.strip_prefix("font-") {
        let weight = match value {
            "thin" => Some(100),
            "extralight" => Some(200),
            "light" => Some(300),
            "normal" => Some(400),
            "medium" => Some(500),
            "semibold" => Some(600),
            "bold" => Some(700),
            "extrabold" => Some(800),
            "black" => Some(900),
            _ => None,
        };
        if let Some(weight) = weight {
            return d(format!("font-weight:{weight}"));
        }
        let family = match value {
            "sans" => "ui-sans-serif,system-ui,sans-serif",
            "serif" => "ui-serif,Georgia,serif",
            "mono" => "ui-monospace,SFMono-Regular,Menlo,monospace",
            _ => return arbitrary(value).map(|value| (format!("font-family:{value}"), "")),
        };
        return d(format!("font-family:{family}"));
    }
    if let Some(value) = base.strip_prefix("leading-") {
        let resolved = match value {
            "none" => "1".to_string(),
            "tight" => "1.25".to_string(),
            "snug" => "1.375".to_string(),
            "normal" => "1.5".to_string(),
            "relaxed" => "1.625".to_string(),
            "loose" => "2".to_string(),
            _ => spacing(theme, value, false)?,
        };
        return d(format!("line-height:{resolved}"));
    }
    if let Some(value) = base.strip_prefix("tracking-") {
        let resolved = match value {
            "tighter" => "-0.05em",
            "tight" => "-0.025em",
            "normal" => "0em",
            "wide" => "0.025em",
            "wider" => "0.05em",
            "widest" => "0.1em",
            _ => return arbitrary(value).map(|value| (format!("letter-spacing:{value}"), "")),
        };
        return d(format!("letter-spacing:{resolved}"));
    }
    if let Some(value) = base.strip_prefix("align-") {
        let resolved = match value {
            "baseline" | "top" | "middle" | "bottom" | "text-top" | "text-bottom" | "sub"
            | "super" => value,
            _ => return None,
        };
        return d(format!("vertical-align:{resolved}"));
    }
    if let Some(value) = base.strip_prefix("whitespace-") {
        let resolved = match value {
            "normal" | "nowrap" | "pre" | "pre-line" | "pre-wrap" | "break-spaces" => value,
            _ => return None,
        };
        return d(format!("white-space:{resolved}"));
    }
    if let Some(value) = base.strip_prefix("break-") {
        return d(match value {
            "normal" => "overflow-wrap:normal;word-break:normal",
            "words" => "overflow-wrap:break-word",
            "all" => "word-break:break-all",
            "keep" => "word-break:keep-all",
            _ => return None,
        });
    }
    if let Some(value) = base.strip_prefix("list-") {
        return d(match value {
            "none" => "list-style-type:none",
            "disc" => "list-style-type:disc",
            "decimal" => "list-style-type:decimal",
            "inside" => "list-style-position:inside",
            "outside" => "list-style-position:outside",
            _ => return None,
        });
    }

    // Backgrounds and gradients.
    if let Some(value) = base
        .strip_prefix("bg-gradient-to-")
        .or_else(|| base.strip_prefix("bg-linear-to-"))
    {
        let direction = match value {
            "t" => "to top",
            "tr" => "to top right",
            "r" => "to right",
            "br" => "to bottom right",
            "b" => "to bottom",
            "bl" => "to bottom left",
            "l" => "to left",
            "tl" => "to top left",
            _ => return None,
        };
        return d(format!(
            "background-image:linear-gradient({direction},var(--tw-gradient-from,transparent),var(--tw-gradient-via,var(--tw-gradient-to,transparent)),var(--tw-gradient-to,transparent))"
        ));
    }
    for (prefix, property) in [
        ("from-", "--tw-gradient-from"),
        ("via-", "--tw-gradient-via"),
        ("to-", "--tw-gradient-to"),
    ] {
        if let Some(value) = base.strip_prefix(prefix) {
            return d(format!("{property}:{}", color(theme, value)?));
        }
    }
    if let Some(value) = base.strip_prefix("bg-") {
        return d(match value {
            "fixed" | "local" | "scroll" => format!("background-attachment:{value}"),
            "cover" | "contain" | "auto" => format!("background-size:{value}"),
            "repeat" | "no-repeat" | "repeat-x" | "repeat-y" | "repeat-round" | "repeat-space" => {
                format!("background-repeat:{value}")
            }
            "center" | "top" | "bottom" | "left" | "right" => {
                format!("background-position:{value}")
            }
            "none" => "background-image:none".to_string(),
            _ => format!("background-color:{}", color(theme, value)?),
        });
    }

    // Borders and radius.
    if let Some(value) = base.strip_prefix("border-") {
        if let Some(side) = ["x", "y", "t", "r", "b", "l"].iter().find(|side| {
            value == **side
                || value
                    .strip_prefix(**side)
                    .is_some_and(|rest| rest.starts_with('-'))
        }) {
            let rest = value[side.len()..].trim_start_matches('-');
            if rest.is_empty() || rest.chars().all(|ch| ch.is_ascii_digit()) {
                let width = if rest.is_empty() { "1" } else { rest };
                let properties: &[&str] = match *side {
                    "x" => &["border-left-width", "border-right-width"],
                    "y" => &["border-top-width", "border-bottom-width"],
                    "t" => &["border-top-width"],
                    "r" => &["border-right-width"],
                    "b" => &["border-bottom-width"],
                    _ => &["border-left-width"],
                };
                return d(properties
                    .iter()
                    .map(|property| format!("{property}:{width}px"))
                    .collect::<Vec<_>>()
                    .join(";"));
            }
        }
        if value.chars().all(|ch| ch.is_ascii_digit()) {
            return d(format!("border-width:{value}px"));
        }
        if matches!(
            value,
            "solid" | "dashed" | "dotted" | "double" | "hidden" | "none"
        ) {
            return d(format!("border-style:{value}"));
        }
        if let Some(arbitrary) = arbitrary(value) {
            let property = if arbitrary
                .chars()
                .next()
                .is_some_and(|ch| ch.is_ascii_digit())
            {
                "border-width"
            } else {
                "border-color"
            };
            return d(format!("{property}:{arbitrary}"));
        }
        return d(format!("border-color:{}", color(theme, value)?));
    }
    if let Some(value) = base.strip_prefix("rounded-") {
        let (corner, size) = ["tl", "tr", "br", "bl", "t", "r", "b", "l"]
            .iter()
            .find_map(|corner| {
                if value == *corner {
                    Some((*corner, ""))
                } else {
                    value
                        .strip_prefix(corner)
                        .and_then(|rest| rest.strip_prefix('-'))
                        .map(|size| (*corner, size))
                }
            })
            .unwrap_or(("", value));
        let radius = match size {
            "" => "0.25rem",
            "none" => "0",
            "xs" => "0.125rem",
            "sm" => "0.25rem",
            "md" => "0.375rem",
            "lg" => "0.5rem",
            "xl" => "0.75rem",
            "2xl" => "1rem",
            "3xl" => "1.5rem",
            "4xl" => "2rem",
            "full" => "9999px",
            _ => return arbitrary(size).map(|value| (format!("border-radius:{value}"), "")),
        };
        let properties: &[&str] = match corner {
            "t" => &["border-top-left-radius", "border-top-right-radius"],
            "r" => &["border-top-right-radius", "border-bottom-right-radius"],
            "b" => &["border-bottom-right-radius", "border-bottom-left-radius"],
            "l" => &["border-top-left-radius", "border-bottom-left-radius"],
            "tl" => &["border-top-left-radius"],
            "tr" => &["border-top-right-radius"],
            "br" => &["border-bottom-right-radius"],
            "bl" => &["border-bottom-left-radius"],
            _ => &["border-radius"],
        };
        return d(properties
            .iter()
            .map(|property| format!("{property}:{radius}"))
            .collect::<Vec<_>>()
            .join(";"));
    }
    if let Some(value) = base.strip_prefix("shadow-") {
        let shadow = match value {
            "xs" => "0 1px 2px 0 rgb(0 0 0 / 0.05)",
            "sm" => "0 1px 3px 0 rgb(0 0 0 / 0.1),0 1px 2px -1px rgb(0 0 0 / 0.1)",
            "md" => "0 4px 6px -1px rgb(0 0 0 / 0.1),0 2px 4px -2px rgb(0 0 0 / 0.1)",
            "lg" => "0 10px 15px -3px rgb(0 0 0 / 0.1),0 4px 6px -4px rgb(0 0 0 / 0.1)",
            "xl" => "0 20px 25px -5px rgb(0 0 0 / 0.1),0 8px 10px -6px rgb(0 0 0 / 0.1)",
            "2xl" => "0 25px 50px -12px rgb(0 0 0 / 0.25)",
            "inner" => "inset 0 2px 4px 0 rgb(0 0 0 / 0.05)",
            "none" => "0 0 #0000",
            _ => return arbitrary(value).map(|value| (format!("box-shadow:{value}"), "")),
        };
        return d(format!("box-shadow:{shadow}"));
    }
    if let Some(value) = base.strip_prefix("ring-") {
        if value.chars().all(|ch| ch.is_ascii_digit()) {
            return d(format!(
                "box-shadow:0 0 0 {value}px var(--tw-ring-color,currentColor)"
            ));
        }
        return d(format!("--tw-ring-color:{}", color(theme, value)?));
    }
    if let Some(value) = base.strip_prefix("outline-") {
        if value.chars().all(|ch| ch.is_ascii_digit()) {
            return d(format!("outline:{value}px solid"));
        }
        return d(format!("outline-color:{}", color(theme, value)?));
    }

    // Colour-valued single properties.
    for (prefix, property) in [
        ("fill-", "fill"),
        ("caret-", "caret-color"),
        ("accent-", "accent-color"),
        ("decoration-", "text-decoration-color"),
    ] {
        if let Some(value) = base.strip_prefix(prefix) {
            return d(format!("{property}:{}", color(theme, value)?));
        }
    }
    if let Some(value) = base.strip_prefix("stroke-") {
        if value.chars().all(|ch| ch.is_ascii_digit()) {
            return d(format!("stroke-width:{value}"));
        }
        return d(format!("stroke:{}", color(theme, value)?));
    }

    // Effects and miscellany.
    if let Some(value) = base.strip_prefix("opacity-") {
        let percent: f64 = value.parse().ok()?;
        return d(format!("opacity:{}", trim_num(percent / 100.0)));
    }
    for (prefix, property) in [
        ("overflow-x-", "overflow-x"),
        ("overflow-y-", "overflow-y"),
        ("overflow-", "overflow"),
    ] {
        if let Some(value) = base.strip_prefix(prefix) {
            if matches!(value, "auto" | "hidden" | "clip" | "visible" | "scroll") {
                return d(format!("{property}:{value}"));
            }
            return None;
        }
    }
    if let Some(value) = base.strip_prefix("object-") {
        if matches!(value, "contain" | "cover" | "fill" | "none" | "scale-down") {
            return d(format!("object-fit:{value}"));
        }
        return None;
    }
    if let Some(value) = base.strip_prefix("aspect-") {
        return d(match value {
            "auto" => "aspect-ratio:auto".to_string(),
            "square" => "aspect-ratio:1 / 1".to_string(),
            "video" => "aspect-ratio:16 / 9".to_string(),
            _ => format!("aspect-ratio:{}", arbitrary(value)?),
        });
    }
    if let Some(value) = base.strip_prefix("cursor-") {
        if value.chars().all(|ch| ch.is_ascii_lowercase() || ch == '-') {
            return d(format!("cursor:{value}"));
        }
        return None;
    }
    if let Some(value) = base.strip_prefix("select-") {
        if matches!(value, "none" | "text" | "all" | "auto") {
            return d(format!("user-select:{value}"));
        }
        return None;
    }
    if let Some(value) = base.strip_prefix("pointer-events-") {
        if matches!(value, "none" | "auto") {
            return d(format!("pointer-events:{value}"));
        }
        return None;
    }
    if let Some(value) = base.strip_prefix("duration-") {
        let ms: u32 = value.parse().ok()?;
        return d(format!("transition-duration:{ms}ms"));
    }
    if let Some(value) = base.strip_prefix("delay-") {
        let ms: u32 = value.parse().ok()?;
        return d(format!("transition-delay:{ms}ms"));
    }
    if let Some(value) = base.strip_prefix("ease-") {
        let timing = match value {
            "linear" => "linear",
            "in" => "cubic-bezier(0.4,0,1,1)",
            "out" => "cubic-bezier(0,0,0.2,1)",
            "in-out" => "cubic-bezier(0.4,0,0.2,1)",
            _ => return arbitrary(value).map(|v| (format!("transition-timing-function:{v}"), "")),
        };
        return d(format!("transition-timing-function:{timing}"));
    }
    for (prefix, property) in [
        ("scale-x-", "scale-x"),
        ("scale-y-", "scale-y"),
        ("scale-", "scale"),
    ] {
        if let Some(value) = base.strip_prefix(prefix) {
            let percent: f64 = value.parse().ok()?;
            let scale = trim_num(percent / 100.0 * if negative { -1.0 } else { 1.0 });
            return d(match property {
                "scale-x" => format!("scale:{scale} 1"),
                "scale-y" => format!("scale:1 {scale}"),
                _ => format!("scale:{scale}"),
            });
        }
    }
    if let Some(value) = base.strip_prefix("rotate-") {
        let degrees: f64 = value.parse().ok()?;
        return d(format!(
            "rotate:{}{}deg",
            if negative { "-" } else { "" },
            trim_num(degrees)
        ));
    }
    for (prefix, axis) in [("translate-x-", "x"), ("translate-y-", "y")] {
        if let Some(value) = base.strip_prefix(prefix) {
            let resolved = spacing(theme, value, negative)?;
            return d(if axis == "x" {
                format!("translate:{resolved} 0")
            } else {
                format!("translate:0 {resolved}")
            });
        }
    }
    for (prefix, property) in [("backdrop-blur-", "backdrop-filter"), ("blur-", "filter")] {
        if let Some(value) = base.strip_prefix(prefix) {
            let radius = match value {
                "none" => "0",
                "xs" => "4px",
                "sm" => "8px",
                "md" => "12px",
                "lg" => "16px",
                "xl" => "24px",
                "2xl" => "40px",
                "3xl" => "64px",
                _ => return arbitrary(value).map(|v| (format!("{property}:blur({v})"), "")),
            };
            return d(format!("{property}:blur({radius})"));
        }
    }
    if base == "blur" {
        return d("filter:blur(8px)");
    }
    if base == "backdrop-blur" {
        return d("backdrop-filter:blur(8px)");
    }

    None
}
