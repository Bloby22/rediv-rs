//! Active-link matching: is this link the page we are on?

use crate::pattern::Pattern;
use crate::url::Location;

/// How an active link is decided.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ActiveMatch {
    /// Active only on exactly this path. The right choice for the
    /// root link and for leaf pages.
    Exact,
    /// Active on this path and everything under it, on a segment
    /// boundary: `/users` is active on `/users/42` but not on
    /// `/users2`. The root `/` is the exception — as a prefix it
    /// would always be active, so it behaves as [`ActiveMatch::Exact`].
    #[default]
    Prefix,
}

/// Whether a link to `target` is active at `current`.
///
/// Only paths are compared: query strings and fragments on either side
/// are ignored, trailing slashes do not matter, and segments are
/// compared decoded, so `/a%20b` and `/a b` are the same place.
pub fn is_active(current: &str, target: &str, mode: ActiveMatch) -> bool {
    let current = Location::parse(current).segments();
    let target = Location::parse(target).segments();
    match mode {
        ActiveMatch::Exact => current == target,
        ActiveMatch::Prefix => {
            if target.is_empty() {
                return current.is_empty();
            }
            current.len() >= target.len() && current[..target.len()] == target[..]
        }
    }
}

/// Whether a route pattern is active at `current` — the pattern
/// matches, parameters and all. An unparseable pattern is never
/// active.
pub fn is_pattern_active(current: &str, pattern: &str) -> bool {
    Pattern::parse(pattern).is_ok_and(|pattern| pattern.matches(current))
}
