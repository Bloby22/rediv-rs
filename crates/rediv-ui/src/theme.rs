//! Design tokens: semantic colors (light and dark), a spacing scale,
//! corner radii and typography, plus generation of the CSS custom
//! properties and component stylesheet that style the class names the
//! components emit (`btn`, `input`, `card`, …).
//!
//! ```
//! use rediv_ui::{Color, Theme};
//!
//! let theme = Theme::light().with_primary(Color::from_hex("#e11d48").unwrap());
//! let css = theme.css_variables();
//! assert!(css.contains("--rediv-color-primary: #e11d48;"));
//! // The readable text color on that primary is picked by contrast.
//! assert!(css.contains("--rediv-color-on-primary: #ffffff;"));
//! ```

use std::fmt;

/// An sRGB color. Construct with [`Color::rgb`] or [`Color::from_hex`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Color {
    /// Red channel, 0–255.
    pub r: u8,
    /// Green channel, 0–255.
    pub g: u8,
    /// Blue channel, 0–255.
    pub b: u8,
}

impl Color {
    /// Pure black.
    pub const BLACK: Color = Color::rgb(0, 0, 0);
    /// Pure white.
    pub const WHITE: Color = Color::rgb(255, 255, 255);

    /// A color from its channels.
    pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
        Color { r, g, b }
    }

    /// Parse `#rgb` or `#rrggbb` (the `#` is optional, case does not
    /// matter). Returns `None` for anything else.
    pub fn from_hex(hex: &str) -> Option<Color> {
        let hex = hex.strip_prefix('#').unwrap_or(hex);
        let digit = |byte: u8| (byte as char).to_digit(16).map(|value| value as u8);
        let bytes = hex.as_bytes();
        match bytes.len() {
            3 => Some(Color::rgb(
                digit(bytes[0])? * 17,
                digit(bytes[1])? * 17,
                digit(bytes[2])? * 17,
            )),
            6 => {
                let pair =
                    |index: usize| Some(digit(bytes[index])? * 16 + digit(bytes[index + 1])?);
                Some(Color::rgb(pair(0)?, pair(2)?, pair(4)?))
            }
            _ => None,
        }
    }

    /// The `#rrggbb` form, lowercase.
    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    /// WCAG relative luminance, 0.0 (black) to 1.0 (white).
    pub fn luminance(&self) -> f64 {
        fn linear(channel: u8) -> f64 {
            let value = f64::from(channel) / 255.0;
            if value <= 0.03928 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * linear(self.r) + 0.7152 * linear(self.g) + 0.0722 * linear(self.b)
    }

    /// WCAG contrast ratio against `other`, 1.0 (identical) to 21.0
    /// (black on white). Order does not matter.
    pub fn contrast_ratio(&self, other: Color) -> f64 {
        let (lighter, darker) = {
            let (a, b) = (self.luminance(), other.luminance());
            if a >= b { (a, b) } else { (b, a) }
        };
        (lighter + 0.05) / (darker + 0.05)
    }

    /// Black or white — whichever reads better on this color.
    pub fn readable_text(&self) -> Color {
        if self.contrast_ratio(Color::WHITE) >= self.contrast_ratio(Color::BLACK) {
            Color::WHITE
        } else {
            Color::BLACK
        }
    }

    /// Blend toward `other`; `amount` is clamped to `0.0..=1.0`, where
    /// 0 keeps `self` and 1 gives `other`.
    pub fn mix(&self, other: Color, amount: f64) -> Color {
        let amount = amount.clamp(0.0, 1.0);
        let channel = |from: u8, to: u8| {
            (f64::from(from) + (f64::from(to) - f64::from(from)) * amount).round() as u8
        };
        Color::rgb(
            channel(self.r, other.r),
            channel(self.g, other.g),
            channel(self.b, other.b),
        )
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex())
    }
}

/// Light or dark color scheme.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Mode {
    /// Light scheme (the default).
    #[default]
    Light,
    /// Dark scheme.
    Dark,
}

impl Mode {
    /// `"light"` or `"dark"`, for a `data-theme` attribute.
    pub fn as_str(&self) -> &'static str {
        match self {
            Mode::Light => "light",
            Mode::Dark => "dark",
        }
    }

    /// The other mode.
    pub fn toggled(&self) -> Mode {
        match self {
            Mode::Light => Mode::Dark,
            Mode::Dark => Mode::Light,
        }
    }
}

/// The semantic color tokens. Every `on_*` color is the text/icon color
/// to use on top of the matching filled color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SemanticColors {
    /// Main call to action.
    pub primary: Color,
    /// Text on `primary`.
    pub on_primary: Color,
    /// Supporting actions.
    pub secondary: Color,
    /// Text on `secondary`.
    pub on_secondary: Color,
    /// Destructive actions and errors.
    pub danger: Color,
    /// Text on `danger`.
    pub on_danger: Color,
    /// Positive state.
    pub success: Color,
    /// Text on `success`.
    pub on_success: Color,
    /// Caution.
    pub warning: Color,
    /// Text on `warning`.
    pub on_warning: Color,
    /// Plain gray fills.
    pub neutral: Color,
    /// Text on `neutral`.
    pub on_neutral: Color,
    /// Page background.
    pub background: Color,
    /// Card/dialog background.
    pub surface: Color,
    /// Recessed background (skeleton, progress track, code).
    pub surface_muted: Color,
    /// Main text.
    pub text: Color,
    /// Secondary text.
    pub text_muted: Color,
    /// Borders and dividers.
    pub border: Color,
}

fn hex(value: &str) -> Color {
    Color::from_hex(value).expect("built-in palette hex is valid")
}

impl SemanticColors {
    /// The default light palette.
    pub fn light() -> SemanticColors {
        SemanticColors {
            primary: hex("#2563eb"),
            on_primary: Color::WHITE,
            secondary: hex("#7c3aed"),
            on_secondary: Color::WHITE,
            danger: hex("#dc2626"),
            on_danger: Color::WHITE,
            success: hex("#16a34a"),
            on_success: Color::WHITE,
            warning: hex("#f59e0b"),
            on_warning: hex("#1c1917"),
            neutral: hex("#52525b"),
            on_neutral: Color::WHITE,
            background: Color::WHITE,
            surface: Color::WHITE,
            surface_muted: hex("#f4f4f5"),
            text: hex("#18181b"),
            text_muted: hex("#52525b"),
            border: hex("#e4e4e7"),
        }
    }

    /// The default dark palette.
    pub fn dark() -> SemanticColors {
        SemanticColors {
            primary: hex("#60a5fa"),
            on_primary: hex("#0a1628"),
            secondary: hex("#a78bfa"),
            on_secondary: hex("#1e1033"),
            danger: hex("#f87171"),
            on_danger: hex("#2a0a0a"),
            success: hex("#4ade80"),
            on_success: hex("#052e12"),
            warning: hex("#fbbf24"),
            on_warning: hex("#2a1a00"),
            neutral: hex("#a1a1aa"),
            on_neutral: hex("#18181b"),
            background: hex("#09090b"),
            surface: hex("#18181b"),
            surface_muted: hex("#27272a"),
            text: hex("#fafafa"),
            text_muted: hex("#a1a1aa"),
            border: hex("#3f3f46"),
        }
    }

    /// The palette for a mode.
    pub fn for_mode(mode: Mode) -> SemanticColors {
        match mode {
            Mode::Light => SemanticColors::light(),
            Mode::Dark => SemanticColors::dark(),
        }
    }
}

/// The spacing scale in pixels; index into it with [`spacing`].
/// Step 4 is 12px, step 6 is 24px, and so on — a 4px-based rhythm
/// with a couple of half steps at the small end.
pub const SPACING_SCALE: [u32; 10] = [0, 2, 4, 8, 12, 16, 24, 32, 48, 64];

/// Spacing in pixels for a scale step, or `None` past the end.
pub fn spacing(step: usize) -> Option<u32> {
    SPACING_SCALE.get(step).copied()
}

/// Spacing as a CSS length (`"16px"`) for a scale step.
pub fn spacing_css(step: usize) -> Option<String> {
    spacing(step).map(|pixels| format!("{pixels}px"))
}

/// Corner radius tokens, in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Radius {
    /// Small controls and badges.
    pub sm: u32,
    /// Buttons and inputs.
    pub md: u32,
    /// Cards and dialogs.
    pub lg: u32,
    /// Large surfaces.
    pub xl: u32,
    /// Fully rounded (pills, avatars, switches).
    pub full: u32,
}

impl Default for Radius {
    fn default() -> Radius {
        Radius {
            sm: 4,
            md: 8,
            lg: 12,
            xl: 16,
            full: 9999,
        }
    }
}

/// Typography tokens: font stack, size scale in pixels, weights.
#[derive(Clone, Debug, PartialEq)]
pub struct Typography {
    /// CSS `font-family` stack.
    pub font_family: String,
    /// Extra-small text (captions, badges).
    pub size_xs: u32,
    /// Small text.
    pub size_sm: u32,
    /// Body text.
    pub size_base: u32,
    /// Large text.
    pub size_lg: u32,
    /// Extra-large text / headings.
    pub size_xl: u32,
    /// Normal weight.
    pub weight_normal: u16,
    /// Medium weight.
    pub weight_medium: u16,
    /// Semibold weight.
    pub weight_semibold: u16,
    /// Bold weight.
    pub weight_bold: u16,
    /// Unitless line height for body text.
    pub line_height: f64,
}

impl Default for Typography {
    fn default() -> Typography {
        Typography {
            font_family:
                "system-ui, -apple-system, \"Segoe UI\", Roboto, Helvetica, Arial, sans-serif"
                    .to_string(),
            size_xs: 12,
            size_sm: 14,
            size_base: 16,
            size_lg: 18,
            size_xl: 24,
            weight_normal: 400,
            weight_medium: 500,
            weight_semibold: 600,
            weight_bold: 700,
            line_height: 1.5,
        }
    }
}

/// A full theme: mode, semantic colors, radius and typography tokens.
/// Start from [`Theme::light`] / [`Theme::dark`] and override fields or
/// use [`Theme::with_primary`]; then emit [`Theme::css_variables`] or
/// the whole [`Theme::stylesheet`].
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    /// Light or dark scheme.
    pub mode: Mode,
    /// Semantic colors.
    pub colors: SemanticColors,
    /// Corner radii.
    pub radius: Radius,
    /// Typography.
    pub typography: Typography,
}

impl Default for Theme {
    fn default() -> Theme {
        Theme::light()
    }
}

impl Theme {
    /// The default light theme.
    pub fn light() -> Theme {
        Theme::for_mode(Mode::Light)
    }

    /// The default dark theme.
    pub fn dark() -> Theme {
        Theme::for_mode(Mode::Dark)
    }

    /// The default theme for a mode.
    pub fn for_mode(mode: Mode) -> Theme {
        Theme {
            mode,
            colors: SemanticColors::for_mode(mode),
            radius: Radius::default(),
            typography: Typography::default(),
        }
    }

    /// Replace the primary color, picking the readable text color for
    /// `on_primary` by contrast.
    pub fn with_primary(mut self, primary: Color) -> Theme {
        self.colors.on_primary = primary.readable_text();
        self.colors.primary = primary;
        self
    }

    /// CSS custom properties for this theme. Light themes target
    /// `:root`; dark themes target `[data-theme="dark"]`, so both can
    /// live in one stylesheet and the page toggles the attribute.
    pub fn css_variables(&self) -> String {
        let selector = match self.mode {
            Mode::Light => ":root",
            Mode::Dark => "[data-theme=\"dark\"]",
        };
        self.css_variables_for(selector)
    }

    /// CSS custom properties under a selector of your choice.
    pub fn css_variables_for(&self, selector: &str) -> String {
        let colors = &self.colors;
        let radius = &self.radius;
        let type_ = &self.typography;
        let mut out = format!("{selector} {{\n");
        let mut var = |name: &str, value: String| {
            out.push_str(&format!("  --rediv-{name}: {value};\n"));
        };
        var("color-primary", colors.primary.to_hex());
        var("color-on-primary", colors.on_primary.to_hex());
        var("color-secondary", colors.secondary.to_hex());
        var("color-on-secondary", colors.on_secondary.to_hex());
        var("color-danger", colors.danger.to_hex());
        var("color-on-danger", colors.on_danger.to_hex());
        var("color-success", colors.success.to_hex());
        var("color-on-success", colors.on_success.to_hex());
        var("color-warning", colors.warning.to_hex());
        var("color-on-warning", colors.on_warning.to_hex());
        var("color-neutral", colors.neutral.to_hex());
        var("color-on-neutral", colors.on_neutral.to_hex());
        var("color-background", colors.background.to_hex());
        var("color-surface", colors.surface.to_hex());
        var("color-surface-muted", colors.surface_muted.to_hex());
        var("color-text", colors.text.to_hex());
        var("color-text-muted", colors.text_muted.to_hex());
        var("color-border", colors.border.to_hex());
        for (step, pixels) in SPACING_SCALE.iter().enumerate() {
            var(&format!("space-{step}"), format!("{pixels}px"));
        }
        var("radius-sm", format!("{}px", radius.sm));
        var("radius-md", format!("{}px", radius.md));
        var("radius-lg", format!("{}px", radius.lg));
        var("radius-xl", format!("{}px", radius.xl));
        var("radius-full", format!("{}px", radius.full));
        var("font-family", type_.font_family.clone());
        var("font-size-xs", format!("{}px", type_.size_xs));
        var("font-size-sm", format!("{}px", type_.size_sm));
        var("font-size-base", format!("{}px", type_.size_base));
        var("font-size-lg", format!("{}px", type_.size_lg));
        var("font-size-xl", format!("{}px", type_.size_xl));
        var("font-weight-normal", type_.weight_normal.to_string());
        var("font-weight-medium", type_.weight_medium.to_string());
        var("font-weight-semibold", type_.weight_semibold.to_string());
        var("font-weight-bold", type_.weight_bold.to_string());
        var("line-height", type_.line_height.to_string());
        out.push_str("}\n");
        out
    }

    /// This theme's variables plus the component stylesheet that styles
    /// every class the components emit, in terms of those variables.
    pub fn stylesheet(&self) -> String {
        format!("{}{}", self.css_variables(), COMPONENT_CSS)
    }

    /// Light variables on `:root`, dark variables under
    /// `[data-theme="dark"]`, and the component stylesheet once — the
    /// usual setup for a page with a theme toggle.
    pub fn combined_stylesheet() -> String {
        format!(
            "{}{}{}",
            Theme::light().css_variables(),
            Theme::dark().css_variables(),
            COMPONENT_CSS
        )
    }
}

/// The component stylesheet, written against the `--rediv-*` custom
/// properties from [`Theme::css_variables`]. Exposed so you can ship it
/// separately from the variables (e.g. variables inline, this cached).
pub const COMPONENT_CSS: &str = include_str!("components.css");
