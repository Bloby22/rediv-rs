//! `application/x-www-form-urlencoded` serialization and parsing.
//!
//! This is the format browsers use for plain form submissions and query
//! strings: `name=Ada+Lovelace&tag=rust&tag=wasm`. Repeated keys are kept
//! in order by [`parse`]; use [`parse_multi`] to group them.

use std::collections::BTreeMap;
use std::fmt;

/// Why a urlencoded string could not be parsed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecodeError {
    /// A `%` not followed by two hex digits; carries the offending segment.
    InvalidPercentEncoding(String),
    /// Percent-decoded bytes that are not valid UTF-8.
    InvalidUtf8(String),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPercentEncoding(segment) => {
                write!(f, "invalid percent-encoding in {segment:?}")
            }
            Self::InvalidUtf8(segment) => {
                write!(f, "percent-decoded value is not valid UTF-8 in {segment:?}")
            }
        }
    }
}

impl std::error::Error for DecodeError {}

/// Percent-encode one key or value. Unreserved characters
/// (`A-Z a-z 0-9 - _ . ~`) pass through, space becomes `+`, everything
/// else becomes `%XX` over the UTF-8 bytes.
pub fn encode_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// Decode one key or value: `+` becomes space, `%XX` becomes a byte, and
/// the result must be valid UTF-8.
pub fn decode_component(value: &str) -> Result<String, DecodeError> {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' => {
                let hex = value
                    .get(i + 1..i + 3)
                    .ok_or_else(|| DecodeError::InvalidPercentEncoding(value.to_string()))?;
                let byte = u8::from_str_radix(hex, 16)
                    .map_err(|_| DecodeError::InvalidPercentEncoding(value.to_string()))?;
                out.push(byte);
                i += 3;
            }
            byte => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8(out).map_err(|_| DecodeError::InvalidUtf8(value.to_string()))
}

/// Serialize key/value pairs, keeping repeated keys in order.
pub fn serialize<'a>(pairs: impl IntoIterator<Item = (&'a str, &'a str)>) -> String {
    pairs
        .into_iter()
        .map(|(key, value)| format!("{}={}", encode_component(key), encode_component(value)))
        .collect::<Vec<_>>()
        .join("&")
}

/// Parse a urlencoded string into ordered pairs. Empty segments are
/// skipped, a key without `=` gets an empty value, and repeated keys are
/// all kept.
pub fn parse(input: &str) -> Result<Vec<(String, String)>, DecodeError> {
    let mut pairs = Vec::new();
    for segment in input.split('&') {
        if segment.is_empty() {
            continue;
        }
        let (key, value) = match segment.split_once('=') {
            Some((key, value)) => (key, value),
            None => (segment, ""),
        };
        pairs.push((decode_component(key)?, decode_component(value)?));
    }
    Ok(pairs)
}

/// Parse into a map; for repeated keys the last value wins.
pub fn parse_map(input: &str) -> Result<BTreeMap<String, String>, DecodeError> {
    Ok(parse(input)?.into_iter().collect())
}

/// Parse into a map grouping repeated keys, values in submission order.
pub fn parse_multi(input: &str) -> Result<BTreeMap<String, Vec<String>>, DecodeError> {
    let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (key, value) in parse(input)? {
        map.entry(key).or_default().push(value);
    }
    Ok(map)
}
