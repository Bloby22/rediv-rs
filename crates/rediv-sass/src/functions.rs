//! Built-in Sass functions: colour, math, list, map and string helpers.
//!
//! Returns `None` for names that are not built in, so the evaluator can
//! fall back to user functions and then to plain CSS passthrough.

use crate::error::Error;
use crate::value::{Color, Separator, Value, format_number, named_color, values_equal};

pub fn call_builtin(name: &str, args: &[Value]) -> Option<Result<Value, Error>> {
    let result = match name {
        // Colour constructors and adjustments.
        "rgb" | "rgba" => color_rgb(args),
        "hsl" | "hsla" => color_hsl(args),
        "lighten" => adjust_lightness(args, 1.0),
        "darken" => adjust_lightness(args, -1.0),
        "saturate" => adjust_saturation(args, 1.0),
        "desaturate" => adjust_saturation(args, -1.0),
        "adjust-hue" => adjust_hue(args),
        "grayscale" => with_hsl(args, |h, _, l| (h, 0.0, l)),
        "complement" => with_hsl(args, |h, s, l| (h + 180.0, s, l)),
        "invert" => invert(args),
        "mix" => mix(args),
        "opacify" | "fade-in" => adjust_alpha(args, 1.0),
        "transparentize" | "fade-out" => adjust_alpha(args, -1.0),
        "red" => channel(args, |c| c.r),
        "green" => channel(args, |c| c.g),
        "blue" => channel(args, |c| c.b),
        "hue" => channel(args, |c| c.to_hsl().0),
        "saturation" => channel(args, |c| c.to_hsl().1 * 100.0),
        "lightness" => channel(args, |c| c.to_hsl().2 * 100.0),
        "alpha" | "opacity" => channel(args, |c| c.a),

        // Math.
        "percentage" => percentage(args),
        "round" => math1(args, f64::round),
        "ceil" => math1(args, f64::ceil),
        "floor" => math1(args, f64::floor),
        "abs" => math1(args, f64::abs),
        "min" => min_max(args, true),
        "max" => min_max(args, false),
        "unit" => unit(args),
        "unitless" => unitless(args),
        "comparable" => comparable(args),

        // Lists.
        "length" => Ok(Value::number(args.first().map_or(0, |v| match v {
            Value::List(items, _) => items.len(),
            Value::Map(pairs) => pairs.len(),
            Value::Null => 0,
            _ => 1,
        }) as f64)),
        "nth" => nth(args),
        "append" => append(args),
        "join" => join(args),
        "index" => index(args),
        "is-bracketed" => Ok(Value::Bool(false)),
        "list-separator" => Ok(Value::ident(match args.first() {
            Some(Value::List(_, Separator::Comma)) => "comma",
            Some(Value::List(_, Separator::Slash)) => "slash",
            _ => "space",
        })),

        // Maps.
        "map-get" => map_get(args),
        "map-has-key" => Ok(Value::Bool(map_get(args).is_ok_and(|v| v != Value::Null))),
        "map-keys" => map_parts(args, true),
        "map-values" => map_parts(args, false),
        "map-merge" => map_merge(args),
        "map-remove" => map_remove(args),

        // Strings and introspection.
        "quote" => Ok(Value::string(
            args.first().map_or(String::new(), Value::to_interpolation),
        )),
        "unquote" => Ok(Value::ident(
            args.first().map_or(String::new(), Value::to_interpolation),
        )),
        "str-length" => Ok(Value::number(
            args.first()
                .map_or(0, |v| v.to_interpolation().chars().count()) as f64,
        )),
        "str-index" => str_index(args),
        "str-insert" => str_insert(args),
        "str-slice" => str_slice(args),
        "to-upper-case" => Ok(string_map(args, str::to_uppercase)),
        "to-lower-case" => Ok(string_map(args, str::to_lowercase)),
        "type-of" => Ok(Value::ident(args.first().map_or("null", Value::type_name))),
        "inspect" => Ok(Value::ident(
            args.first().map_or("null".into(), Value::to_css),
        )),
        "if" => match args {
            [condition, yes, no] => Ok(if condition.is_truthy() {
                yes.clone()
            } else {
                no.clone()
            }),
            _ => Err(Error::message("if() takes 3 arguments")),
        },
        _ => return None,
    };
    Some(result)
}

fn need<'a>(args: &'a [Value], index: usize, name: &str) -> Result<&'a Value, Error> {
    args.get(index)
        .ok_or_else(|| Error::message(format!("missing argument {} for {name}()", index + 1)))
}

fn as_color(value: &Value) -> Result<Color, Error> {
    match value {
        Value::Color(color) => Ok(*color),
        Value::Str(text, _) => {
            named_color(text).ok_or_else(|| Error::message(format!("{text} is not a colour")))
        }
        other => Err(Error::message(format!(
            "{} is not a colour",
            other.to_css()
        ))),
    }
}

fn as_percent(value: &Value) -> Result<f64, Error> {
    match value.as_number() {
        Some((n, "%")) => Ok(n / 100.0),
        Some((n, "")) => Ok(n),
        _ => Err(Error::message(format!(
            "{} is not a percentage",
            value.to_css()
        ))),
    }
}

fn channel_value(value: &Value) -> Result<f64, Error> {
    match value.as_number() {
        Some((n, "%")) => Ok(n / 100.0 * 255.0),
        Some((n, "")) => Ok(n),
        _ => Err(Error::message(format!(
            "{} is not a colour channel",
            value.to_css()
        ))),
    }
}

fn color_rgb(args: &[Value]) -> Result<Value, Error> {
    // rgba($color, $alpha) form.
    if args.len() == 2 {
        if let Ok(color) = as_color(&args[0]) {
            return Ok(Value::Color(Color::rgba(
                color.r,
                color.g,
                color.b,
                as_percent(&args[1])?,
            )));
        }
    }
    let r = channel_value(need(args, 0, "rgb")?)?;
    let g = channel_value(need(args, 1, "rgb")?)?;
    let b = channel_value(need(args, 2, "rgb")?)?;
    let a = match args.get(3) {
        Some(value) => as_percent(value)?,
        None => 1.0,
    };
    Ok(Value::Color(Color::rgba(r, g, b, a)))
}

fn color_hsl(args: &[Value]) -> Result<Value, Error> {
    let (h, _) = need(args, 0, "hsl")?
        .as_number()
        .ok_or_else(|| Error::message("hue must be a number"))?;
    let s = as_percent(need(args, 1, "hsl")?)?;
    let l = as_percent(need(args, 2, "hsl")?)?;
    let a = match args.get(3) {
        Some(value) => as_percent(value)?,
        None => 1.0,
    };
    Ok(Value::Color(Color::from_hsl(h, s, l, a)))
}

fn with_hsl(
    args: &[Value],
    adjust: impl Fn(f64, f64, f64) -> (f64, f64, f64),
) -> Result<Value, Error> {
    let color = as_color(need(args, 0, "color")?)?;
    let (h, s, l) = color.to_hsl();
    let (h, s, l) = adjust(h, s, l);
    Ok(Value::Color(Color::from_hsl(h, s, l, color.a)))
}

fn adjust_lightness(args: &[Value], sign: f64) -> Result<Value, Error> {
    let amount = as_percent(need(args, 1, "lighten")?)?;
    with_hsl(args, |h, s, l| (h, s, (l + sign * amount).clamp(0.0, 1.0)))
}

fn adjust_saturation(args: &[Value], sign: f64) -> Result<Value, Error> {
    let amount = as_percent(need(args, 1, "saturate")?)?;
    with_hsl(args, |h, s, l| (h, (s + sign * amount).clamp(0.0, 1.0), l))
}

fn adjust_hue(args: &[Value]) -> Result<Value, Error> {
    let (degrees, _) = need(args, 1, "adjust-hue")?
        .as_number()
        .ok_or_else(|| Error::message("degrees must be a number"))?;
    with_hsl(args, |h, s, l| (h + degrees, s, l))
}

fn invert(args: &[Value]) -> Result<Value, Error> {
    let color = as_color(need(args, 0, "invert")?)?;
    let weight = match args.get(1) {
        Some(value) => as_percent(value)?,
        None => 1.0,
    };
    let inverted = Color::rgba(255.0 - color.r, 255.0 - color.g, 255.0 - color.b, color.a);
    Ok(Value::Color(mix_colors(inverted, color, weight)))
}

fn mix_colors(first: Color, second: Color, weight: f64) -> Color {
    let w = weight.clamp(0.0, 1.0);
    Color::rgba(
        first.r * w + second.r * (1.0 - w),
        first.g * w + second.g * (1.0 - w),
        first.b * w + second.b * (1.0 - w),
        first.a * w + second.a * (1.0 - w),
    )
}

fn mix(args: &[Value]) -> Result<Value, Error> {
    let first = as_color(need(args, 0, "mix")?)?;
    let second = as_color(need(args, 1, "mix")?)?;
    let weight = match args.get(2) {
        Some(value) => as_percent(value)?,
        None => 0.5,
    };
    Ok(Value::Color(mix_colors(first, second, weight)))
}

fn adjust_alpha(args: &[Value], sign: f64) -> Result<Value, Error> {
    let color = as_color(need(args, 0, "opacify")?)?;
    let amount = as_percent(need(args, 1, "opacify")?)?;
    Ok(Value::Color(Color::rgba(
        color.r,
        color.g,
        color.b,
        (color.a + sign * amount).clamp(0.0, 1.0),
    )))
}

fn channel(args: &[Value], get: impl Fn(Color) -> f64) -> Result<Value, Error> {
    Ok(Value::number(get(as_color(need(args, 0, "color")?)?)))
}

fn percentage(args: &[Value]) -> Result<Value, Error> {
    let (n, unit) = need(args, 0, "percentage")?
        .as_number()
        .ok_or_else(|| Error::message("percentage() needs a number"))?;
    if !unit.is_empty() {
        return Err(Error::message("percentage() needs a unitless number"));
    }
    Ok(Value::Number(n * 100.0, "%".into()))
}

fn math1(args: &[Value], f: impl Fn(f64) -> f64) -> Result<Value, Error> {
    let (n, unit) = need(args, 0, "math")?
        .as_number()
        .ok_or_else(|| Error::message("expected a number"))?;
    Ok(Value::Number(f(n), unit.to_string()))
}

fn min_max(args: &[Value], is_min: bool) -> Result<Value, Error> {
    let mut best: Option<(f64, String)> = None;
    for arg in args {
        let (n, unit) = arg
            .as_number()
            .ok_or_else(|| Error::message("min()/max() need numbers"))?;
        match &best {
            None => best = Some((n, unit.to_string())),
            Some((best_n, best_unit)) => {
                if !best_unit.is_empty() && !unit.is_empty() && best_unit != unit {
                    // Mixed units stay a CSS function.
                    let name = if is_min { "min" } else { "max" };
                    let inner = args
                        .iter()
                        .map(Value::to_css)
                        .collect::<Vec<_>>()
                        .join(", ");
                    return Ok(Value::ident(format!("{name}({inner})")));
                }
                if (is_min && n < *best_n) || (!is_min && n > *best_n) {
                    best = Some((n, unit.to_string()));
                }
            }
        }
    }
    let (n, unit) = best.ok_or_else(|| Error::message("min()/max() need arguments"))?;
    Ok(Value::Number(n, unit))
}

fn unit(args: &[Value]) -> Result<Value, Error> {
    let (_, unit) = need(args, 0, "unit")?
        .as_number()
        .ok_or_else(|| Error::message("unit() needs a number"))?;
    Ok(Value::string(unit))
}

fn unitless(args: &[Value]) -> Result<Value, Error> {
    let (_, unit) = need(args, 0, "unitless")?
        .as_number()
        .ok_or_else(|| Error::message("unitless() needs a number"))?;
    Ok(Value::Bool(unit.is_empty()))
}

fn comparable(args: &[Value]) -> Result<Value, Error> {
    let (_, a) = need(args, 0, "comparable")?
        .as_number()
        .ok_or_else(|| Error::message("comparable() needs numbers"))?;
    let (_, b) = need(args, 1, "comparable")?
        .as_number()
        .ok_or_else(|| Error::message("comparable() needs numbers"))?;
    Ok(Value::Bool(a == b || a.is_empty() || b.is_empty()))
}

fn nth(args: &[Value]) -> Result<Value, Error> {
    let list = need(args, 0, "nth")?.as_list();
    let (n, _) = need(args, 1, "nth")?
        .as_number()
        .ok_or_else(|| Error::message("nth() index must be a number"))?;
    let index = if n < 0.0 {
        list.len() as i64 + n as i64
    } else {
        n as i64 - 1
    };
    list.get(index as usize)
        .cloned()
        .ok_or_else(|| Error::message(format!("index {n} out of bounds for nth()")))
}

fn append(args: &[Value]) -> Result<Value, Error> {
    let mut list = need(args, 0, "append")?.as_list();
    let separator = match args.first() {
        Some(Value::List(_, sep)) => *sep,
        _ => Separator::Space,
    };
    list.push(need(args, 1, "append")?.clone());
    Ok(Value::List(list, separator))
}

fn join(args: &[Value]) -> Result<Value, Error> {
    let mut list = need(args, 0, "join")?.as_list();
    list.extend(need(args, 1, "join")?.as_list());
    let separator = match args.get(2) {
        Some(Value::Str(text, _)) if text == "comma" => Separator::Comma,
        Some(Value::Str(text, _)) if text == "slash" => Separator::Slash,
        _ => Separator::Space,
    };
    Ok(Value::List(list, separator))
}

fn index(args: &[Value]) -> Result<Value, Error> {
    let list = need(args, 0, "index")?.as_list();
    let needle = need(args, 1, "index")?;
    for (i, item) in list.iter().enumerate() {
        if values_equal(item, needle) {
            return Ok(Value::number(i as f64 + 1.0));
        }
    }
    Ok(Value::Null)
}

fn as_map(value: &Value) -> Result<&Vec<(Value, Value)>, Error> {
    match value {
        Value::Map(pairs) => Ok(pairs),
        Value::List(items, _) if items.is_empty() => {
            // Sass treats () as both an empty list and an empty map; the
            // caller gets a leak-free empty via map_get handling instead.
            Err(Error::message("empty"))
        }
        other => Err(Error::message(format!("{} is not a map", other.to_css()))),
    }
}

fn map_get(args: &[Value]) -> Result<Value, Error> {
    let map = need(args, 0, "map-get")?;
    if matches!(map, Value::List(items, _) if items.is_empty()) {
        return Ok(Value::Null);
    }
    let pairs = as_map(map)?;
    let key = need(args, 1, "map-get")?;
    for (k, v) in pairs {
        if values_equal(k, key) {
            return Ok(v.clone());
        }
    }
    Ok(Value::Null)
}

fn map_parts(args: &[Value], keys: bool) -> Result<Value, Error> {
    let map = need(args, 0, "map-keys")?;
    if matches!(map, Value::List(items, _) if items.is_empty()) {
        return Ok(Value::List(Vec::new(), Separator::Comma));
    }
    let pairs = as_map(map)?;
    Ok(Value::List(
        pairs
            .iter()
            .map(|(k, v)| if keys { k.clone() } else { v.clone() })
            .collect(),
        Separator::Comma,
    ))
}

fn map_merge(args: &[Value]) -> Result<Value, Error> {
    let mut pairs = match need(args, 0, "map-merge")? {
        Value::Map(pairs) => pairs.clone(),
        Value::List(items, _) if items.is_empty() => Vec::new(),
        other => return Err(Error::message(format!("{} is not a map", other.to_css()))),
    };
    let second = match need(args, 1, "map-merge")? {
        Value::Map(pairs) => pairs.clone(),
        Value::List(items, _) if items.is_empty() => Vec::new(),
        other => return Err(Error::message(format!("{} is not a map", other.to_css()))),
    };
    for (key, value) in second {
        if let Some(existing) = pairs.iter_mut().find(|(k, _)| values_equal(k, &key)) {
            existing.1 = value;
        } else {
            pairs.push((key, value));
        }
    }
    Ok(Value::Map(pairs))
}

fn map_remove(args: &[Value]) -> Result<Value, Error> {
    let pairs = match need(args, 0, "map-remove")? {
        Value::Map(pairs) => pairs.clone(),
        Value::List(items, _) if items.is_empty() => Vec::new(),
        other => return Err(Error::message(format!("{} is not a map", other.to_css()))),
    };
    Ok(Value::Map(
        pairs
            .into_iter()
            .filter(|(k, _)| !args[1..].iter().any(|key| values_equal(k, key)))
            .collect(),
    ))
}

/// The text of a string argument and whether it was quoted.
fn text_arg(args: &[Value], index: usize, name: &str) -> Result<(Vec<char>, bool), Error> {
    match need(args, index, name)? {
        Value::Str(text, quoted) => Ok((text.chars().collect(), *quoted)),
        other => Err(Error::message(format!(
            "{name}(): {} is not a string",
            other.to_css()
        ))),
    }
}

fn int_arg(args: &[Value], index: usize, name: &str) -> Result<i64, Error> {
    match need(args, index, name)? {
        Value::Number(number, _) if number.fract() == 0.0 => Ok(*number as i64),
        other => Err(Error::message(format!(
            "{name}(): {} is not an integer",
            other.to_css()
        ))),
    }
}

/// `str-index($string, $substring)`: the 1-based character position of the
/// first occurrence, or `null`.
fn str_index(args: &[Value]) -> Result<Value, Error> {
    let text: String = text_arg(args, 0, "str-index")?.0.into_iter().collect();
    let needle: String = text_arg(args, 1, "str-index")?.0.into_iter().collect();
    Ok(match text.find(&needle) {
        Some(byte) => Value::number((text[..byte].chars().count() + 1) as f64),
        None => Value::Null,
    })
}

/// `str-insert($string, $insert, $index)`: positive indexes count from the
/// start, negative ones from the end.
fn str_insert(args: &[Value]) -> Result<Value, Error> {
    let (mut text, quoted) = text_arg(args, 0, "str-insert")?;
    let (insert, _) = text_arg(args, 1, "str-insert")?;
    let index = int_arg(args, 2, "str-insert")?;
    let length = text.len() as i64;
    let at = if index < 0 {
        length.saturating_add(index).saturating_add(1)
    } else {
        index.saturating_sub(1)
    }
    .clamp(0, length) as usize;
    text.splice(at..at, insert);
    Ok(Value::Str(text.into_iter().collect(), quoted))
}

/// `str-slice($string, $start-at, $end-at: -1)`: both ends are 1-based and
/// inclusive; negative positions count from the end.
fn str_slice(args: &[Value]) -> Result<Value, Error> {
    let (text, quoted) = text_arg(args, 0, "str-slice")?;
    let length = text.len() as i64;
    let position = |index: i64| {
        if index < 0 {
            length.saturating_add(index).saturating_add(1)
        } else {
            index
        }
    };
    let start = position(int_arg(args, 1, "str-slice")?).max(1);
    let end = match args.get(2) {
        Some(_) => position(int_arg(args, 2, "str-slice")?),
        None => length,
    }
    .min(length);
    let slice = if start > end {
        String::new()
    } else {
        text[(start - 1) as usize..end as usize].iter().collect()
    };
    Ok(Value::Str(slice, quoted))
}

fn string_map(args: &[Value], f: impl Fn(&str) -> String) -> Value {
    match args.first() {
        Some(Value::Str(text, quoted)) => Value::Str(f(text), *quoted),
        Some(other) => Value::ident(f(&other.to_interpolation())),
        None => Value::ident(""),
    }
}

pub fn format_css_number(value: f64) -> String {
    format_number(value)
}
