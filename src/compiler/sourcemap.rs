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
        let mut s = format!(
            "{{\"version\":1,\"source\":{:?},\"generated\":{:?},\"lines\":[",
            source, generated
        );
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
