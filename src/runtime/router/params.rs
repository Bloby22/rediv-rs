//! Route parameter collection.

use std::collections::HashMap;

pub type Params = HashMap<String, String>;

pub fn match_path(pattern: &str, path: &str) -> Option<Params> {
    let pattern_segments = pattern.trim_matches('/').split('/');
    let path_segments = path.trim_matches('/').split('/');
    let mut params = Params::new();
    let mut pattern_segments = pattern_segments.peekable();
    let mut path_segments = path_segments.peekable();

    loop {
        match (pattern_segments.next(), path_segments.next()) {
            (None, None) => return Some(params),
            (Some(segment), Some(value)) if segment.starts_with(':') => {
                params.insert(segment[1..].to_owned(), value.to_owned());
            }
            (Some(segment), Some(value)) if segment == value => {}
            _ => return None,
        }
    }
}
