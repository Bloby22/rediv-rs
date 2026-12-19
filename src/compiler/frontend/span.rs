/// Position in the source `.rsx` file. `line` and `col` are 1-based.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub line: u32,
    pub col: u32,
}

impl Span {
    pub const fn new(start: usize, end: usize, line: u32, col: u32) -> Self {
        Span {
            start,
            end,
            line,
            col,
        }
    }
    /// Span defined only by line and column (for tests and synthetic nodes).
    pub const fn at(line: u32, col: u32) -> Self {
        Span {
            start: 0,
            end: 0,
            line,
            col,
        }
    }
    pub fn is_dummy(&self) -> bool {
        self.line == 0
    }
}
