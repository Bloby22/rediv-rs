//! Maps lines in generated `.rs` code back to `.rsx`,
//! so rustc/cargo errors can be translated to the correct source location.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapEntry {
    pub gen_line: u32,
    pub src_line: u32,
    pub src_col: u32,
}

#[derive(Debug, Clone, Default)]
pub struct SourceMap {
    /// Sorted by `gen_line`.
    pub entries: Vec<MapEntry>,
}

impl SourceMap {
    /// Position in `.rsx` (line, column) for a generated code line (1-based).
    /// When a line has no own entry, the nearest previous entry is used.
    pub fn lookup(&self, gen_line: u32) -> Option<(u32, u32)> {
        let idx = self.entries.partition_point(|e| e.gen_line <= gen_line);
        if idx == 0 {
            return None;
        }
        let e = self.entries[idx - 1];
        Some((e.src_line, e.src_col))
    }

    pub fn to_json(&self, source: &str, generated: &str) -> String {
        let mut s = String::from("{\"version\":1,\"source\":");
        push_json_string(&mut s, source);
        s.push_str(",\"generated\":");
        push_json_string(&mut s, generated);
        s.push_str(",\"lines\":[");
        for (i, e) in self.entries.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&format!("[{},{},{}]", e.gen_line, e.src_line, e.src_col));
        }
        s.push_str("]}");
        s
    }
}

/// Appends `value` as a JSON string literal, including the quotes.
///
/// Rust's `{:?}` debug formatting is not a substitute: it escapes control
/// characters as `\u{1}`, which JSON parsers reject. JSON requires the
/// `\u0001` form, so the escaping is spelled out here.
fn push_json_string(out: &mut String, value: &str) {
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}
