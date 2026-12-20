//! Sass values: numbers with units, strings, colours, booleans, null,
//! lists and maps — plus the arithmetic and comparison rules between them.

use std::fmt;

use crate::error::Error;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Number(f64, String),
    /// `quoted` distinguishes `"text"` from a bare identifier.
    Str(String, bool),
    Color(Color),
    Bool(bool),
    Null,
    List(Vec<Value>, Separator),
    Map(Vec<(Value, Value)>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Separator {
    Space,
    Comma,
    Slash,
}

impl Value {
    pub fn number(value: f64) -> Self {
        Value::Number(value, String::new())
    }

    pub fn string(value: impl Into<String>) -> Self {
        Value::Str(value.into(), true)
    }

    pub fn ident(value: impl Into<String>) -> Self {
        Value::Str(value.into(), false)
    }

    pub fn is_truthy(&self) -> bool {
        !matches!(self, Value::Bool(false) | Value::Null)
    }

    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Number(..) => "number",
            Value::Str(..) => "string",
            Value::Color(_) => "color",
            Value::Bool(_) => "bool",
            Value::Null => "null",
            Value::List(..) => "list",
            Value::Map(_) => "map",
        }
    }

    /// Render as CSS. Strings keep their quotes; interpolation uses
    /// [`Value::to_interpolation`] instead.
    pub fn to_css(&self) -> String {
        match self {
            Value::Number(value, unit) => format!("{}{unit}", format_number(*value)),
            Value::Str(text, true) => format!("\"{}\"", text.replace('"', "\\\"")),
            Value::Str(text, false) => text.clone(),
            Value::Color(color) => color.to_css(),
            Value::Bool(value) => value.to_string(),
            Value::Null => String::new(),
            Value::List(items, separator) => {
                let joiner = match separator {
                    Separator::Space => " ",
                    Separator::Comma => ", ",
                    Separator::Slash => "/",
                };
                items
                    .iter()
                    .filter(|item| **item != Value::Null)
                    .map(Value::to_css)
                    .collect::<Vec<_>>()
                    .join(joiner)
            }
            Value::Map(pairs) => {
                let inner = pairs
                    .iter()
                    .map(|(k, v)| format!("{}: {}", k.to_css(), v.to_css()))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("({inner})")
            }
        }
    }

    /// Render inside `#{…}`: strings lose their quotes, null is empty.
    pub fn to_interpolation(&self) -> String {
        match self {
            Value::Str(text, _) => text.clone(),
            Value::Null => String::new(),
            other => other.to_css(),
        }
    }

    pub fn as_number(&self) -> Option<(f64, &str)> {
        match self {
            Value::Number(value, unit) => Some((*value, unit)),
            _ => None,
        }
    }

    pub fn as_list(&self) -> Vec<Value> {
        match self {
            Value::List(items, _) => items.clone(),
            Value::Null => Vec::new(),
            other => vec![other.clone()],
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_css())
    }
}

pub fn format_number(value: f64) -> String {
    if value == value.trunc() && value.abs() < 1e15 {
        return format!("{}", value as i64);
    }
    let mut text = format!("{value:.10}");
    while text.contains('.') && text.ends_with('0') {
        text.pop();
    }
    if text.ends_with('.') {
        text.pop();
    }
    text
}

/// An RGBA colour. Channels are 0–255, alpha 0–1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: f64,
    pub g: f64,
    pub b: f64,
    pub a: f64,
}

impl Color {
    pub fn rgb(r: f64, g: f64, b: f64) -> Self {
        Self {
            r: clamp255(r),
            g: clamp255(g),
            b: clamp255(b),
            a: 1.0,
        }
    }

    pub fn rgba(r: f64, g: f64, b: f64, a: f64) -> Self {
        Self {
            r: clamp255(r),
            g: clamp255(g),
            b: clamp255(b),
            a: a.clamp(0.0, 1.0),
        }
    }

    pub fn from_hex(hex: &str) -> Option<Self> {
        let hex = hex.strip_prefix('#')?;
        let parse = |s: &str| u8::from_str_radix(s, 16).ok().map(f64::from);
        match hex.len() {
            3 => Some(Self::rgb(
                parse(&hex[0..1].repeat(2))?,
                parse(&hex[1..2].repeat(2))?,
                parse(&hex[2..3].repeat(2))?,
            )),
            4 => Some(Self::rgba(
                parse(&hex[0..1].repeat(2))?,
                parse(&hex[1..2].repeat(2))?,
                parse(&hex[2..3].repeat(2))?,
                parse(&hex[3..4].repeat(2))? / 255.0,
            )),
            6 => Some(Self::rgb(
                parse(&hex[0..2])?,
                parse(&hex[2..4])?,
                parse(&hex[4..6])?,
            )),
            8 => Some(Self::rgba(
                parse(&hex[0..2])?,
                parse(&hex[2..4])?,
                parse(&hex[4..6])?,
                parse(&hex[6..8])? / 255.0,
            )),
            _ => None,
        }
    }

    pub fn from_hsl(h: f64, s: f64, l: f64, a: f64) -> Self {
        let h = ((h % 360.0) + 360.0) % 360.0 / 360.0;
        let s = s.clamp(0.0, 1.0);
        let l = l.clamp(0.0, 1.0);
        let (r, g, b) = if s == 0.0 {
            (l, l, l)
        } else {
            let q = if l < 0.5 {
                l * (1.0 + s)
            } else {
                l + s - l * s
            };
            let p = 2.0 * l - q;
            (
                hue_to_rgb(p, q, h + 1.0 / 3.0),
                hue_to_rgb(p, q, h),
                hue_to_rgb(p, q, h - 1.0 / 3.0),
            )
        };
        Self::rgba(r * 255.0, g * 255.0, b * 255.0, a)
    }

    /// (hue 0–360, saturation 0–1, lightness 0–1)
    pub fn to_hsl(self) -> (f64, f64, f64) {
        let (r, g, b) = (self.r / 255.0, self.g / 255.0, self.b / 255.0);
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let l = (max + min) / 2.0;
        if (max - min).abs() < f64::EPSILON {
            return (0.0, 0.0, l);
        }
        let d = max - min;
        let s = if l > 0.5 {
            d / (2.0 - max - min)
        } else {
            d / (max + min)
        };
        let h = if max == r {
            (g - b) / d + if g < b { 6.0 } else { 0.0 }
        } else if max == g {
            (b - r) / d + 2.0
        } else {
            (r - g) / d + 4.0
        };
        (h * 60.0, s, l)
    }

    pub fn to_css(self) -> String {
        if self.a == 0.0 && self.r == 0.0 && self.g == 0.0 && self.b == 0.0 {
            return "transparent".to_string();
        }
        if self.a >= 1.0 {
            // Sass prints the keyword when it is no longer than the hex.
            for name in COLOR_NAMES {
                if let Some(named) = named_color(name) {
                    if named.r == self.r.round()
                        && named.g == self.g.round()
                        && named.b == self.b.round()
                        && name.len() <= 7
                    {
                        return name.to_string();
                    }
                }
            }
            format!(
                "#{:02x}{:02x}{:02x}",
                self.r.round() as u8,
                self.g.round() as u8,
                self.b.round() as u8
            )
        } else {
            format!(
                "rgba({}, {}, {}, {})",
                self.r.round() as u8,
                self.g.round() as u8,
                self.b.round() as u8,
                format_number(self.a)
            )
        }
    }
}

fn clamp255(value: f64) -> f64 {
    value.clamp(0.0, 255.0)
}

fn hue_to_rgb(p: f64, q: f64, mut t: f64) -> f64 {
    if t < 0.0 {
        t += 1.0;
    }
    if t > 1.0 {
        t -= 1.0;
    }
    if t < 1.0 / 6.0 {
        p + (q - p) * 6.0 * t
    } else if t < 1.0 / 2.0 {
        q
    } else if t < 2.0 / 3.0 {
        p + (q - p) * (2.0 / 3.0 - t) * 6.0
    } else {
        p
    }
}

/// A small table of CSS colour keywords.
pub fn named_color(name: &str) -> Option<Color> {
    let hex = match name.to_ascii_lowercase().as_str() {
        "black" => "#000000",
        "white" => "#ffffff",
        "red" => "#ff0000",
        "green" => "#008000",
        "blue" => "#0000ff",
        "yellow" => "#ffff00",
        "orange" => "#ffa500",
        "purple" => "#800080",
        "pink" => "#ffc0cb",
        "brown" => "#a52a2a",
        "gray" | "grey" => "#808080",
        "silver" => "#c0c0c0",
        "maroon" => "#800000",
        "olive" => "#808000",
        "lime" => "#00ff00",
        "aqua" | "cyan" => "#00ffff",
        "teal" => "#008080",
        "navy" => "#000080",
        "fuchsia" | "magenta" => "#ff00ff",
        "gold" => "#ffd700",
        "coral" => "#ff7f50",
        "salmon" => "#fa8072",
        "khaki" => "#f0e68c",
        "beige" => "#f5f5dc",
        "ivory" => "#fffff0",
        "turquoise" => "#40e0d0",
        "violet" => "#ee82ee",
        "indigo" => "#4b0082",
        "crimson" => "#dc143c",
        "tomato" => "#ff6347",
        "orchid" => "#da70d6",
        "plum" => "#dda0dd",
        "skyblue" => "#87ceeb",
        "steelblue" => "#4682b4",
        "seagreen" => "#2e8b57",
        "slategray" | "slategrey" => "#708090",
        "darkgray" | "darkgrey" => "#a9a9a9",
        "lightgray" | "lightgrey" => "#d3d3d3",
        "dimgray" | "dimgrey" => "#696969",
        "royalblue" => "#4169e1",
        "midnightblue" => "#191970",
        "forestgreen" => "#228b22",
        "firebrick" => "#b22222",
        "chocolate" => "#d2691e",
        "peru" => "#cd853f",
        "sienna" => "#a0522d",
        "tan" => "#d2b48c",
        "wheat" => "#f5deb3",
        "snow" => "#fffafa",
        "azure" => "#f0ffff",
        "lavender" => "#e6e6fa",
        "hotpink" => "#ff69b4",
        "deeppink" => "#ff1493",
        "limegreen" => "#32cd32",
        "mediumblue" => "#0000cd",
        "darkblue" => "#00008b",
        "darkgreen" => "#006400",
        "darkred" => "#8b0000",
        "transparent" => return Some(Color::rgba(0.0, 0.0, 0.0, 0.0)),
        _ => return None,
    };
    Color::from_hex(hex)
}

type NumberPair<'a> = ((f64, &'a str), (f64, &'a str));

fn numbers<'a>(left: &'a Value, right: &'a Value, op: &str) -> Result<NumberPair<'a>, Error> {
    match (left.as_number(), right.as_number()) {
        (Some(l), Some(r)) => Ok((l, r)),
        _ => Err(Error::message(format!(
            "undefined operation {} {op} {}",
            left.to_css(),
            right.to_css()
        ))),
    }
}

fn check_units(left: &str, right: &str, op: &str) -> Result<String, Error> {
    if left == right {
        Ok(left.to_string())
    } else if left.is_empty() {
        Ok(right.to_string())
    } else if right.is_empty() {
        Ok(left.to_string())
    } else {
        Err(Error::message(format!(
            "incompatible units {left} and {right} for {op}"
        )))
    }
}

pub fn binary_op(op: &str, left: &Value, right: &Value) -> Result<Value, Error> {
    match op {
        "==" => return Ok(Value::Bool(values_equal(left, right))),
        "!=" => return Ok(Value::Bool(!values_equal(left, right))),
        "and" => {
            return Ok(if left.is_truthy() {
                right.clone()
            } else {
                left.clone()
            });
        }
        "or" => {
            return Ok(if left.is_truthy() {
                left.clone()
            } else {
                right.clone()
            });
        }
        "+" => {
            // String concatenation, like Sass.
            if matches!(left, Value::Str(..)) || matches!(right, Value::Str(..)) {
                let quoted = matches!(left, Value::Str(_, true));
                return Ok(Value::Str(
                    format!("{}{}", left.to_interpolation(), right.to_interpolation()),
                    quoted,
                ));
            }
            let ((l, lu), (r, ru)) = numbers(left, right, op)?;
            return Ok(Value::Number(l + r, check_units(lu, ru, op)?));
        }
        "-" => {
            let ((l, lu), (r, ru)) = numbers(left, right, op)?;
            return Ok(Value::Number(l - r, check_units(lu, ru, op)?));
        }
        "*" => {
            let ((l, lu), (r, ru)) = numbers(left, right, op)?;
            if !lu.is_empty() && !ru.is_empty() {
                return Err(Error::message(format!("{lu}*{ru} is not a valid CSS unit")));
            }
            let unit = if lu.is_empty() { ru } else { lu };
            return Ok(Value::Number(l * r, unit.to_string()));
        }
        "/" => {
            let ((l, lu), (r, ru)) = numbers(left, right, op)?;
            if r == 0.0 {
                return Err(Error::message("division by zero"));
            }
            let unit = if lu == ru {
                String::new()
            } else if ru.is_empty() {
                lu.to_string()
            } else if lu.is_empty() {
                return Err(Error::message(format!("1/{ru} is not a valid CSS unit")));
            } else {
                return Err(Error::message(format!(
                    "incompatible units {lu} and {ru} for /"
                )));
            };
            return Ok(Value::Number(l / r, unit));
        }
        "%" => {
            let ((l, lu), (r, ru)) = numbers(left, right, op)?;
            if r == 0.0 {
                return Err(Error::message("modulo by zero"));
            }
            return Ok(Value::Number(l % r, check_units(lu, ru, op)?));
        }
        "<" | ">" | "<=" | ">=" => {
            let ((l, lu), (r, ru)) = numbers(left, right, op)?;
            check_units(lu, ru, op)?;
            let result = match op {
                "<" => l < r,
                ">" => l > r,
                "<=" => l <= r,
                _ => l >= r,
            };
            return Ok(Value::Bool(result));
        }
        _ => {}
    }
    Err(Error::message(format!("unknown operator {op}")))
}

pub fn values_equal(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Number(l, lu), Value::Number(r, ru)) => lu == ru && (l - r).abs() < 1e-9,
        (Value::Str(l, _), Value::Str(r, _)) => l == r,
        _ => left == right,
    }
}

const COLOR_NAMES: [&str; 24] = [
    "black", "white", "red", "green", "blue", "yellow", "orange", "purple", "pink", "brown",
    "gray", "silver", "maroon", "olive", "lime", "aqua", "teal", "navy", "fuchsia", "gold",
    "coral", "salmon", "khaki", "beige",
];
