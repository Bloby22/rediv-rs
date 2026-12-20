//! Tests for the compiler source map (`src/compiler/frontend/sourcemap.rs`).
//!
//! The compiler module only exists natively with the `compiler` feature:
//! `cargo test --no-default-features --features compiler --test sourcemap`.
#![cfg(feature = "compiler")]

use rediv::compiler::sourcemap::{MapEntry, SourceMap};

fn entry(gen_line: u32, src_line: u32, src_col: u32) -> MapEntry {
    MapEntry {
        gen_line,
        src_line,
        src_col,
    }
}

#[test]
fn lookup_returns_exact_and_nearest_previous_entry() {
    let map = SourceMap {
        entries: vec![entry(1, 1, 1), entry(5, 3, 9), entry(9, 7, 2)],
    };
    assert_eq!(map.lookup(5), Some((3, 9)));
    // Lines without their own entry fall back to the nearest previous one.
    assert_eq!(map.lookup(7), Some((3, 9)));
    assert_eq!(map.lookup(100), Some((7, 2)));
}

#[test]
fn lookup_before_first_entry_and_on_empty_map_is_none() {
    let map = SourceMap {
        entries: vec![entry(4, 2, 1)],
    };
    assert_eq!(map.lookup(1), None);
    assert_eq!(map.lookup(3), None);
    assert_eq!(SourceMap::default().lookup(1), None);
}

#[test]
fn to_json_writes_paths_and_entries() {
    let map = SourceMap {
        entries: vec![entry(1, 1, 1), entry(5, 3, 9)],
    };
    assert_eq!(
        map.to_json("src/app.rsx", "target/app.rs"),
        "{\"version\":1,\"source\":\"src/app.rsx\",\
         \"generated\":\"target/app.rs\",\"lines\":[[1,1,1],[5,3,9]]}"
    );
    assert_eq!(
        SourceMap::default().to_json("a.rsx", "a.rs"),
        "{\"version\":1,\"source\":\"a.rsx\",\"generated\":\"a.rs\",\"lines\":[]}"
    );
}

#[test]
fn to_json_escapes_strings_as_json_not_rust_debug() {
    // Quotes, backslashes and whitespace escapes are shared by JSON and
    // Rust debug formatting, but other control characters are not: Rust
    // writes `\u{1}`, which no JSON parser accepts. The output must use
    // the JSON form `\u0001` and must never contain Rust-style escapes.
    let map = SourceMap::default();
    let json = map.to_json("we\"ird\\path\n\t\u{1}.rsx", "příliš.rs");
    assert_eq!(
        json,
        "{\"version\":1,\"source\":\"we\\\"ird\\\\path\\n\\t\\u0001.rsx\",\
         \"generated\":\"příliš.rs\",\"lines\":[]}"
    );
    assert!(!json.contains("\\u{"));
}
