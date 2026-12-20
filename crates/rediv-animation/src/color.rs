//! RGBA colors: parse/format CSS hex and `rgb()`/`rgba()` text, and
//! interpolate between colors.
//!
//! Interpolation is plain per-channel sRGB lerp (what CSS transitions
//! do by default for hex colors), not perceptual (Lab/OKLCH) blending.

use crate::lerp::Lerp;

/// An RGBA color: 8-bit channels plus alpha in `0.0..=1.0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: f64,
}

impl Color {
    pub const TRANSPARENT: Self = Self::rgba(0, 0, 0, 0.0);
    pub const BLACK: Self = Self::rgb(0, 0, 0);
    pub const WHITE: Self = Self::rgb(255, 255, 255);

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: f64) -> Self {
        Self {
            r,
            g,
            b,
            a: if a < 0.0 {
                0.0
            } else if a > 1.0 {
                1.0
            } else {
                a
            },
        }
    }

    pub fn with_alpha(self, a: f64) -> Self {
        Self::rgba(self.r, self.g, self.b, a)
    }

    /// Parse `#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`, `rgb(r, g, b)`,
    /// `rgba(r, g, b, a)` (alpha as `0..1` or a percentage), and a
    /// small set of CSS color keywords (`black`, `white`, `red`,
    /// `green`, `blue`, `yellow`, `cyan`, `magenta`, `gray`/`grey`,
    /// `orange`, `purple`, `pink`, `transparent`). Case-insensitive.
    /// Returns `None` for anything else — this is not a full CSS
    /// color parser (no `hsl()`, `oklch()`, space-separated syntax...).
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim().to_ascii_lowercase();
        if let Some(hex) = text.strip_prefix('#') {
            return Self::parse_hex(hex);
        }
        if let Some(inner) = text
            .strip_prefix("rgba(")
            .and_then(|rest| rest.strip_suffix(')'))
        {
            let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
            if parts.len() != 4 {
                return None;
            }
            return Some(Self::rgba(
                parse_channel(parts[0])?,
                parse_channel(parts[1])?,
                parse_channel(parts[2])?,
                parse_alpha(parts[3])?,
            ));
        }
        if let Some(inner) = text
            .strip_prefix("rgb(")
            .and_then(|rest| rest.strip_suffix(')'))
        {
            let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
            if parts.len() != 3 {
                return None;
            }
            return Some(Self::rgb(
                parse_channel(parts[0])?,
                parse_channel(parts[1])?,
                parse_channel(parts[2])?,
            ));
        }
        Some(match text.as_str() {
            "transparent" => Self::TRANSPARENT,
            "black" => Self::BLACK,
            "white" => Self::WHITE,
            "red" => Self::rgb(255, 0, 0),
            "green" => Self::rgb(0, 128, 0),
            "lime" => Self::rgb(0, 255, 0),
            "blue" => Self::rgb(0, 0, 255),
            "yellow" => Self::rgb(255, 255, 0),
            "cyan" | "aqua" => Self::rgb(0, 255, 255),
            "magenta" | "fuchsia" => Self::rgb(255, 0, 255),
            "gray" | "grey" => Self::rgb(128, 128, 128),
            "orange" => Self::rgb(255, 165, 0),
            "purple" => Self::rgb(128, 0, 128),
            "pink" => Self::rgb(255, 192, 203),
            _ => return None,
        })
    }

    fn parse_hex(hex: &str) -> Option<Self> {
        let digit = |byte: u8| -> Option<u8> { (byte as char).to_digit(16).map(|d| d as u8) };
        let bytes = hex.as_bytes();
        let pair = |index: usize| -> Option<u8> {
            Some(digit(*bytes.get(index)?)? * 16 + digit(*bytes.get(index + 1)?)?)
        };
        let doubled = |index: usize| -> Option<u8> {
            let d = digit(*bytes.get(index)?)?;
            Some(d * 16 + d)
        };
        match bytes.len() {
            3 => Some(Self::rgb(doubled(0)?, doubled(1)?, doubled(2)?)),
            4 => Some(Self::rgba(
                doubled(0)?,
                doubled(1)?,
                doubled(2)?,
                doubled(3)? as f64 / 255.0,
            )),
            6 => Some(Self::rgb(pair(0)?, pair(2)?, pair(4)?)),
            8 => Some(Self::rgba(
                pair(0)?,
                pair(2)?,
                pair(4)?,
                pair(6)? as f64 / 255.0,
            )),
            _ => None,
        }
    }

    /// `#rrggbb`, or `#rrggbbaa` when alpha is below 1.
    pub fn to_hex(self) -> String {
        if self.a >= 1.0 {
            format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
        } else {
            let alpha = (self.a.clamp(0.0, 1.0) * 255.0).round() as u8;
            format!("#{:02x}{:02x}{:02x}{:02x}", self.r, self.g, self.b, alpha)
        }
    }

    /// `rgb(r, g, b)`, or `rgba(r, g, b, a)` when alpha is below 1.
    pub fn to_css(self) -> String {
        if self.a >= 1.0 {
            format!("rgb({}, {}, {})", self.r, self.g, self.b)
        } else {
            format!(
                "rgba({}, {}, {}, {})",
                self.r,
                self.g,
                self.b,
                crate::format::num(self.a)
            )
        }
    }
}

fn parse_channel(text: &str) -> Option<u8> {
    if let Some(percent) = text.strip_suffix('%') {
        let value: f64 = percent.trim().parse().ok()?;
        return Some((value.clamp(0.0, 100.0) / 100.0 * 255.0).round() as u8);
    }
    let value: f64 = text.parse().ok()?;
    Some(value.clamp(0.0, 255.0).round() as u8)
}

fn parse_alpha(text: &str) -> Option<f64> {
    if let Some(percent) = text.strip_suffix('%') {
        let value: f64 = percent.trim().parse().ok()?;
        return Some((value / 100.0).clamp(0.0, 1.0));
    }
    let value: f64 = text.parse().ok()?;
    Some(value.clamp(0.0, 1.0))
}

impl Lerp for Color {
    /// Per-channel sRGB lerp; channels clamp to their valid range, so
    /// overshooting easings saturate instead of wrapping.
    fn lerp(&self, other: &Self, t: f64) -> Self {
        let channel = |from: u8, to: u8| -> u8 {
            (from as f64)
                .lerp(&(to as f64), t)
                .clamp(0.0, 255.0)
                .round() as u8
        };
        Self::rgba(
            channel(self.r, other.r),
            channel(self.g, other.g),
            channel(self.b, other.b),
            self.a.lerp(&other.a, t).clamp(0.0, 1.0),
        )
    }
}
