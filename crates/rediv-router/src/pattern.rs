//! Route patterns: static segments, `:param` captures and a trailing
//! `*wildcard`.
//!
//! ```text
//! /                       root
//! /users/new              static
//! /users/:id              one captured segment
//! /files/*rest            the rest of the path, captured as "rest"
//! /files/*                the rest of the path, captured as "*"
//! ```

use std::cmp::Ordering;
use std::fmt;

use crate::url::{Location, Params, Query, percent_decode, percent_encode};

/// One segment of a [`Pattern`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Segment {
    /// Literal text, stored decoded; matches a segment that decodes to
    /// the same text.
    Static(String),
    /// `:name` — captures exactly one non-empty segment.
    Param(String),
    /// `*` or `*name` — captures the remaining segments (possibly
    /// none), joined with `/`. Only allowed as the last segment. An
    /// unnamed wildcard captures under `"*"`.
    Wildcard(Option<String>),
}

impl Segment {
    /// The capture name, for parameter and wildcard segments.
    pub fn capture_name(&self) -> Option<&str> {
        match self {
            Segment::Static(_) => None,
            Segment::Param(name) => Some(name),
            Segment::Wildcard(name) => Some(name.as_deref().unwrap_or("*")),
        }
    }

    /// Specificity rank: static beats parameter beats wildcard.
    fn rank(&self) -> u8 {
        match self {
            Segment::Static(_) => 2,
            Segment::Param(_) => 1,
            Segment::Wildcard(_) => 0,
        }
    }
}

/// Why a pattern string was rejected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PatternError {
    /// An empty segment, from `//` inside the pattern.
    EmptySegment { pattern: String },
    /// A `:param` or `*wildcard` name that is not
    /// `[A-Za-z_][A-Za-z0-9_]*`.
    InvalidName { pattern: String, segment: String },
    /// A wildcard that is not the last segment.
    WildcardNotLast { pattern: String },
    /// The same capture name used twice.
    DuplicateName { pattern: String, name: String },
    /// A wildcard in a prefix used for nesting; prefixes must be static
    /// and parameter segments only.
    WildcardInPrefix { pattern: String },
}

impl fmt::Display for PatternError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PatternError::EmptySegment { pattern } => {
                write!(f, "route pattern {pattern:?} contains an empty segment")
            }
            PatternError::InvalidName { pattern, segment } => write!(
                f,
                "route pattern {pattern:?} has an invalid capture name in segment {segment:?}"
            ),
            PatternError::WildcardNotLast { pattern } => {
                write!(
                    f,
                    "route pattern {pattern:?} has a wildcard that is not last"
                )
            }
            PatternError::DuplicateName { pattern, name } => {
                write!(f, "route pattern {pattern:?} captures {name:?} twice")
            }
            PatternError::WildcardInPrefix { pattern } => {
                write!(f, "route prefix {pattern:?} must not contain a wildcard")
            }
        }
    }
}

impl std::error::Error for PatternError {}

/// Why building a URL from a pattern failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BuildError {
    /// No value was supplied for this capture. A missing wildcard is
    /// not an error; it builds as empty.
    MissingParam { name: String },
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BuildError::MissingParam { name } => {
                write!(f, "no value supplied for route parameter {name:?}")
            }
        }
    }
}

impl std::error::Error for BuildError {}

/// A parsed route pattern.
///
/// The leading slash is optional and a trailing slash is ignored, so
/// `users/:id`, `/users/:id` and `/users/:id/` are the same pattern.
/// The empty pattern and `/` are the root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pattern {
    segments: Vec<Segment>,
}

impl Pattern {
    /// Parse a pattern string.
    pub fn parse(pattern: &str) -> Result<Pattern, PatternError> {
        let trimmed = pattern.trim_matches('/');
        if trimmed.is_empty() {
            return Ok(Pattern {
                segments: Vec::new(),
            });
        }
        let raw: Vec<&str> = trimmed.split('/').collect();
        let mut segments = Vec::with_capacity(raw.len());
        for (index, segment) in raw.iter().enumerate() {
            if segment.is_empty() {
                return Err(PatternError::EmptySegment {
                    pattern: pattern.to_owned(),
                });
            }
            let parsed = if let Some(name) = segment.strip_prefix(':') {
                if !is_valid_name(name) {
                    return Err(PatternError::InvalidName {
                        pattern: pattern.to_owned(),
                        segment: (*segment).to_owned(),
                    });
                }
                Segment::Param(name.to_owned())
            } else if let Some(name) = segment.strip_prefix('*') {
                if index + 1 != raw.len() {
                    return Err(PatternError::WildcardNotLast {
                        pattern: pattern.to_owned(),
                    });
                }
                if name.is_empty() {
                    Segment::Wildcard(None)
                } else if is_valid_name(name) {
                    Segment::Wildcard(Some(name.to_owned()))
                } else {
                    return Err(PatternError::InvalidName {
                        pattern: pattern.to_owned(),
                        segment: (*segment).to_owned(),
                    });
                }
            } else {
                Segment::Static(percent_decode(segment))
            };
            segments.push(parsed);
        }
        let pattern_obj = Pattern { segments };
        pattern_obj.check_duplicate_names(pattern)?;
        Ok(pattern_obj)
    }

    fn check_duplicate_names(&self, source: &str) -> Result<(), PatternError> {
        let mut seen: Vec<&str> = Vec::new();
        for segment in &self.segments {
            if let Some(name) = segment.capture_name() {
                if seen.contains(&name) {
                    return Err(PatternError::DuplicateName {
                        pattern: source.to_owned(),
                        name: name.to_owned(),
                    });
                }
                seen.push(name);
            }
        }
        Ok(())
    }

    /// The pattern's segments.
    pub fn segments(&self) -> &[Segment] {
        &self.segments
    }

    /// Whether this is the root pattern (`/`).
    pub fn is_root(&self) -> bool {
        self.segments.is_empty()
    }

    /// Whether the pattern ends in a wildcard.
    pub fn has_wildcard(&self) -> bool {
        matches!(self.segments.last(), Some(Segment::Wildcard(_)))
    }

    /// The capture names, in order.
    pub fn param_names(&self) -> Vec<&str> {
        self.segments
            .iter()
            .filter_map(Segment::capture_name)
            .collect()
    }

    /// Match a path (a query string and fragment, if present, are
    /// ignored). Returns the captured parameters, decoded.
    ///
    /// Repeated and trailing slashes in the path are collapsed, and
    /// each segment is percent-decoded after splitting, so `%2F` stays
    /// inside one segment. A parameter never matches an empty segment;
    /// a wildcard matches zero or more segments, so `/files/*rest`
    /// matches `/files` with `rest == ""`.
    pub fn match_path(&self, path: &str) -> Option<Params> {
        self.match_location(&Location::parse(path))
    }

    /// Match an already parsed [`Location`]; only its path is used.
    pub fn match_location(&self, location: &Location) -> Option<Params> {
        let path_segments = location.segments();
        let mut params = Params::new();
        let mut index = 0;
        for segment in &self.segments {
            match segment {
                Segment::Static(text) => {
                    if path_segments.get(index).map(String::as_str) != Some(text.as_str()) {
                        return None;
                    }
                    index += 1;
                }
                Segment::Param(name) => {
                    let value = path_segments.get(index)?;
                    if value.is_empty() {
                        return None;
                    }
                    params.push(name.clone(), value.clone());
                    index += 1;
                }
                Segment::Wildcard(name) => {
                    let rest = path_segments[index..].join("/");
                    params.push(name.clone().unwrap_or_else(|| "*".to_owned()), rest);
                    index = path_segments.len();
                }
            }
        }
        if index == path_segments.len() {
            Some(params)
        } else {
            None
        }
    }

    /// Whether the pattern matches the path, ignoring captures.
    pub fn matches(&self, path: &str) -> bool {
        self.match_path(path).is_some()
    }

    /// Compare specificity with another pattern: at the first segment
    /// where the kinds differ, static beats parameter beats wildcard,
    /// and an exact end beats a wildcard. This is what makes
    /// `/users/new` win over `/users/:id` no matter which was
    /// registered first.
    pub fn compare_specificity(&self, other: &Pattern) -> Ordering {
        let len = self.segments.len().max(other.segments.len());
        for index in 0..len {
            // A pattern that has ended exactly is more specific than
            // one continuing with a wildcard; against a static or
            // parameter segment the two can never match the same path,
            // so the rank only needs to be consistent.
            let mine = self.segments.get(index).map_or(3, Segment::rank);
            let theirs = other.segments.get(index).map_or(3, Segment::rank);
            match mine.cmp(&theirs) {
                Ordering::Equal => {}
                ordering => return ordering,
            }
        }
        Ordering::Equal
    }

    /// Join a prefix pattern with this pattern, for nested routes.
    /// The prefix must not contain a wildcard, and capture names must
    /// not collide across the join.
    pub fn prefixed_by(&self, prefix: &Pattern) -> Result<Pattern, PatternError> {
        if prefix.has_wildcard() {
            return Err(PatternError::WildcardInPrefix {
                pattern: prefix.to_string(),
            });
        }
        let mut segments = prefix.segments.clone();
        segments.extend(self.segments.iter().cloned());
        let joined = Pattern { segments };
        joined.check_duplicate_names(&joined.to_string())?;
        Ok(joined)
    }

    /// Build the path for this pattern from captured-style parameters.
    ///
    /// Values are percent-encoded per segment, so a parameter value
    /// containing `/` becomes `%2F`; a wildcard value keeps its `/`
    /// separators and encodes each piece. Extra parameters are
    /// ignored. A missing parameter is an error; a missing wildcard
    /// builds as empty.
    pub fn build(&self, params: &Params) -> Result<String, BuildError> {
        let mut parts: Vec<String> = Vec::new();
        for segment in &self.segments {
            match segment {
                Segment::Static(text) => parts.push(percent_encode(text)),
                Segment::Param(name) => {
                    let value = params
                        .get(name)
                        .ok_or_else(|| BuildError::MissingParam { name: name.clone() })?;
                    parts.push(percent_encode(value));
                }
                Segment::Wildcard(name) => {
                    let key = name.as_deref().unwrap_or("*");
                    if let Some(value) = params.get(key) {
                        for piece in value.split('/').filter(|piece| !piece.is_empty()) {
                            parts.push(percent_encode(piece));
                        }
                    }
                }
            }
        }
        Ok(format!("/{}", parts.join("/")))
    }

    /// [`Pattern::build`] plus a query string and fragment.
    pub fn build_url(
        &self,
        params: &Params,
        query: &Query,
        fragment: Option<&str>,
    ) -> Result<String, BuildError> {
        let mut url = self.build(params)?;
        if !query.is_empty() {
            url.push('?');
            url.push_str(&query.to_query_string());
        }
        if let Some(fragment) = fragment {
            url.push('#');
            url.push_str(&percent_encode(fragment));
        }
        Ok(url)
    }
}

impl fmt::Display for Pattern {
    /// The normalised pattern: `/users/:id`, `/files/*rest`, `/`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.segments.is_empty() {
            return write!(f, "/");
        }
        for segment in &self.segments {
            write!(f, "/")?;
            match segment {
                Segment::Static(text) => write!(f, "{}", percent_encode(text))?,
                Segment::Param(name) => write!(f, ":{name}")?,
                Segment::Wildcard(Some(name)) => write!(f, "*{name}")?,
                Segment::Wildcard(None) => write!(f, "*")?,
            }
        }
        Ok(())
    }
}

fn is_valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) if first.is_ascii_alphabetic() || first == '_' => {}
        _ => return false,
    }
    chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}

/// Build a URL from a pattern string, parameters, query and fragment in
/// one call: `build_url("/users/:id", &params, &query, None)`.
///
/// Parameters may be anything that converts into [`Params`], such as
/// `[("id", "42")]`.
pub fn build_url(
    pattern: &str,
    params: impl Into<Params>,
    query: &Query,
    fragment: Option<&str>,
) -> Result<String, BuildUrlError> {
    let pattern = Pattern::parse(pattern)?;
    Ok(pattern.build_url(&params.into(), query, fragment)?)
}

/// Why [`build_url`] failed: the pattern did not parse, or a parameter
/// value was missing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BuildUrlError {
    Pattern(PatternError),
    Build(BuildError),
}

impl fmt::Display for BuildUrlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BuildUrlError::Pattern(error) => write!(f, "{error}"),
            BuildUrlError::Build(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for BuildUrlError {}

impl From<PatternError> for BuildUrlError {
    fn from(error: PatternError) -> Self {
        BuildUrlError::Pattern(error)
    }
}

impl From<BuildError> for BuildUrlError {
    fn from(error: BuildError) -> Self {
        BuildUrlError::Build(error)
    }
}
