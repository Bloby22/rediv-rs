//! URL pieces: percent coding, [`Query`], [`Params`] and [`Location`].
//!
//! Everything here is pure Rust and target independent. Parsing is
//! forgiving, like a browser address bar: invalid percent sequences are
//! left as-is and invalid UTF-8 after decoding is replaced lossily,
//! instead of failing the whole navigation.

use std::fmt;
use std::ops::Index;

/// Percent-encode one URL component (a path segment, a query key or
/// value, or a fragment).
///
/// Only the RFC 3986 unreserved characters `A-Z a-z 0-9 - . _ ~` are
/// kept verbatim; everything else, including `/`, `?`, `#`, `&`, `=`
/// and space, becomes `%XX` with uppercase hex. Space is `%20`, never
/// `+`, so encoded output means the same thing in a path and a query.
pub fn percent_encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(byte as char);
            }
            _ => {
                out.push('%');
                out.push_str(&format!("{byte:02X}"));
            }
        }
    }
    out
}

/// Percent-decode one URL component with path semantics: `+` is a
/// literal plus sign.
///
/// A `%` that is not followed by two hex digits is kept verbatim, and
/// decoded bytes that are not valid UTF-8 are replaced with U+FFFD.
pub fn percent_decode(value: &str) -> String {
    decode(value, false)
}

/// Percent-decode one query component: `+` means a space, as in
/// `application/x-www-form-urlencoded`. Otherwise like
/// [`percent_decode`].
pub fn percent_decode_query(value: &str) -> String {
    decode(value, true)
}

fn decode(value: &str, plus_as_space: bool) -> String {
    if !value.contains('%') && !(plus_as_space && value.contains('+')) {
        return value.to_owned();
    }
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 2 < bytes.len() => match (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                (Some(hi), Some(lo)) => {
                    out.push(hi * 16 + lo);
                    i += 3;
                }
                _ => {
                    out.push(b'%');
                    i += 1;
                }
            },
            b'+' if plus_as_space => {
                out.push(b' ');
                i += 1;
            }
            byte => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// An ordered list of decoded `key=value` pairs.
///
/// One type backs both the query string ([`Query`]) and captured route
/// parameters ([`Params`]): repeated keys are preserved in order, which
/// query strings need (`?tag=a&tag=b`) and parameters tolerate.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pairs {
    entries: Vec<(String, String)>,
}

impl Pairs {
    /// An empty list.
    pub fn new() -> Self {
        Self::default()
    }

    /// The first value for `key`, if any.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.as_str())
    }

    /// Every value for `key`, in order.
    pub fn get_all<'a>(&'a self, key: &'a str) -> impl Iterator<Item = &'a str> + 'a {
        self.entries
            .iter()
            .filter(move |(name, _)| name == key)
            .map(|(_, value)| value.as_str())
    }

    /// Whether `key` appears at all.
    pub fn contains(&self, key: &str) -> bool {
        self.entries.iter().any(|(name, _)| name == key)
    }

    /// Append a pair, keeping any existing pairs with the same key.
    pub fn push(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.entries.push((key.into(), value.into()));
    }

    /// Set `key` to a single value, replacing every existing pair with
    /// that key (the replacement keeps the first pair's position).
    pub fn set(&mut self, key: impl Into<String>, value: impl Into<String>) {
        let key = key.into();
        let value = value.into();
        let mut replaced = false;
        self.entries.retain_mut(|(name, existing)| {
            if *name == key {
                if replaced {
                    return false;
                }
                replaced = true;
                *existing = value.clone();
            }
            true
        });
        if !replaced {
            self.entries.push((key, value));
        }
    }

    /// Remove every pair with `key`; returns how many were removed.
    pub fn remove(&mut self, key: &str) -> usize {
        let before = self.entries.len();
        self.entries.retain(|(name, _)| name != key);
        before - self.entries.len()
    }

    /// All pairs in order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.entries
            .iter()
            .map(|(key, value)| (key.as_str(), value.as_str()))
    }

    /// The keys, in order, including repeats.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(|(key, _)| key.as_str())
    }

    /// Number of pairs, counting repeated keys separately.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether there are no pairs.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl<K: Into<String>, V: Into<String>> FromIterator<(K, V)> for Pairs {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
        Self {
            entries: iter
                .into_iter()
                .map(|(key, value)| (key.into(), value.into()))
                .collect(),
        }
    }
}

impl<K: Into<String>, V: Into<String>, const N: usize> From<[(K, V); N]> for Pairs {
    fn from(pairs: [(K, V); N]) -> Self {
        pairs.into_iter().collect()
    }
}

impl Index<&str> for Pairs {
    type Output = str;

    /// The first value for the key. Panics if the key is absent, like
    /// indexing a map; use [`Pairs::get`] when it may be missing.
    fn index(&self, key: &str) -> &str {
        self.get(key)
            .unwrap_or_else(|| panic!("no value for key {key:?}"))
    }
}

/// A parsed query string: ordered pairs, repeated keys preserved.
///
/// Values are stored decoded. `+` decodes to a space while parsing;
/// [`Query::to_query_string`] encodes spaces as `%20`.
pub type Query = Pairs;

/// Route parameters captured by a pattern match, in pattern order.
///
/// A named wildcard `*rest` captures under `rest`; an unnamed `*`
/// captures under the key `"*"`. Values are stored decoded, and a
/// wildcard value keeps its `/` separators.
pub type Params = Pairs;

impl Pairs {
    /// Parse a query string, with or without the leading `?`.
    ///
    /// Pairs are split on `&`; a key without `=` gets an empty value,
    /// and empty parts (`a=1&&b=2`, a trailing `&`) are skipped.
    pub fn parse_query(query: &str) -> Query {
        let query = query.strip_prefix('?').unwrap_or(query);
        let mut pairs = Pairs::new();
        for part in query.split('&') {
            if part.is_empty() {
                continue;
            }
            let (key, value) = match part.split_once('=') {
                Some((key, value)) => (key, value),
                None => (part, ""),
            };
            pairs.push(percent_decode_query(key), percent_decode_query(value));
        }
        pairs
    }

    /// Encode as a query string without the leading `?`:
    /// `tag=a&tag=b%20c`. Empty pairs encode to an empty string.
    pub fn to_query_string(&self) -> String {
        self.entries
            .iter()
            .map(|(key, value)| format!("{}={}", percent_encode(key), percent_encode(value)))
            .collect::<Vec<_>>()
            .join("&")
    }
}

/// A parsed location: path, query and fragment, all decoded except the
/// path, which keeps its percent-encoding (segments are decoded when a
/// pattern matches or [`Location::segments`] is called, so an encoded
/// `%2F` never turns into a separator).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Location {
    /// The path, always starting with `/`. A trailing slash is kept as
    /// written; matching and active-link checks ignore it.
    pub path: String,
    /// The parsed query string.
    pub query: Query,
    /// The fragment without `#`, decoded, if one was present. An empty
    /// fragment (`/page#`) is `Some("")`.
    pub fragment: Option<String>,
}

impl Location {
    /// Parse a path with optional query and fragment:
    /// `/users/42?tab=posts#top`.
    ///
    /// A full `scheme://authority/...` URL is accepted too; the scheme
    /// and authority are dropped. An empty input is the root `/`, and a
    /// missing leading slash is added.
    pub fn parse(input: &str) -> Location {
        let input = strip_origin(input);
        let (before_fragment, fragment) = match input.split_once('#') {
            Some((before, fragment)) => (before, Some(percent_decode(fragment))),
            None => (input, None),
        };
        let (path, query) = match before_fragment.split_once('?') {
            Some((path, query)) => (path, Query::parse_query(query)),
            None => (before_fragment, Query::new()),
        };
        let path = if path.is_empty() {
            "/".to_owned()
        } else if path.starts_with('/') {
            path.to_owned()
        } else {
            format!("/{path}")
        };
        Location {
            path,
            query,
            fragment,
        }
    }

    /// A location for just a path (no query, no fragment). The path is
    /// normalised like [`Location::parse`] normalises it.
    pub fn new(path: impl Into<String>) -> Location {
        let path = path.into();
        let path = if path.is_empty() {
            "/".to_owned()
        } else if path.starts_with('/') {
            path
        } else {
            format!("/{path}")
        };
        Location {
            path,
            query: Query::new(),
            fragment: None,
        }
    }

    /// Replace the query, builder style.
    pub fn with_query(mut self, query: Query) -> Location {
        self.query = query;
        self
    }

    /// Replace the fragment, builder style.
    pub fn with_fragment(mut self, fragment: Option<String>) -> Location {
        self.fragment = fragment;
        self
    }

    /// The decoded, non-empty path segments: `/users/a%20b/` gives
    /// `["users", "a b"]`, and `/` gives none.
    pub fn segments(&self) -> Vec<String> {
        self.path
            .split('/')
            .filter(|segment| !segment.is_empty())
            .map(percent_decode)
            .collect()
    }
}

impl fmt::Display for Location {
    /// `path`, plus `?query` when the query is non-empty, plus
    /// `#fragment` when a fragment is present. The fragment is
    /// re-encoded, so `parse` then `to_string` round-trips.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.path)?;
        if !self.query.is_empty() {
            write!(f, "?{}", self.query.to_query_string())?;
        }
        if let Some(fragment) = &self.fragment {
            write!(f, "#{}", percent_encode(fragment))?;
        }
        Ok(())
    }
}

impl From<&str> for Location {
    fn from(value: &str) -> Location {
        Location::parse(value)
    }
}

impl From<String> for Location {
    fn from(value: String) -> Location {
        Location::parse(&value)
    }
}

fn strip_origin(input: &str) -> &str {
    // Only a leading `scheme://` is an origin. A `://` further along, as
    // in `/login?next=https://host`, belongs to the path or the query.
    let origin = input
        .split_once("://")
        .filter(|(scheme, _)| is_scheme(scheme));
    if let Some((_, rest)) = origin {
        match rest.find('/') {
            Some(index) => &rest[index..],
            None => "/",
        }
    } else {
        input
    }
}

fn is_scheme(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_alphabetic())
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
}

/// Whether a link target is external to the app: it has a scheme
/// (`https:`, `mailto:`, `tel:`, …) or is protocol-relative (`//host`).
/// Fragment-only (`#top`) and empty targets are not external, but the
/// browser should still handle them itself; see the web `Link`.
pub fn is_external_url(target: &str) -> bool {
    if target.starts_with("//") {
        return true;
    }
    let mut chars = target.chars();
    match chars.next() {
        Some(first) if first.is_ascii_alphabetic() => {}
        _ => return false,
    }
    for ch in chars {
        match ch {
            ':' => return true,
            c if c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.') => {}
            _ => return false,
        }
    }
    false
}
