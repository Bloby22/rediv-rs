use super::span::Span;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub severity: Severity,
    pub message: String,
    pub span: Span,
    pub help: Option<String>,
}

impl Diagnostic {
    pub fn error(message: impl Into<String>, span: Span) -> Self {
        Diagnostic {
            severity: Severity::Error,
            message: message.into(),
            span,
            help: None,
        }
    }
    pub fn warning(message: impl Into<String>, span: Span) -> Self {
        Diagnostic {
            severity: Severity::Warning,
            message: message.into(),
            span,
            help: None,
        }
    }
    pub fn with_help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }
    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error
    }

    /// Formatted output in rustc style.
    pub fn render(&self, file: &str, source: &str) -> String {
        let kind = match self.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        let mut s = format!("{kind}: {}\n", self.message);
        if self.span.is_dummy() {
            if let Some(h) = &self.help {
                s.push_str(&format!("  = help: {h}\n"));
            }
            return s;
        }
        let (line, col) = (self.span.line as usize, self.span.col as usize);
        let width = line.to_string().len();
        s.push_str(&format!(
            "{:>w$}--> {file}:{line}:{col}\n",
            "",
            w = width + 1
        ));
        s.push_str(&format!("{:>w$} |\n", "", w = width));
        if let Some(text) = source.lines().nth(line.saturating_sub(1)) {
            s.push_str(&format!("{line:>width$} | {text}\n"));
            s.push_str(&format!(
                "{:>w$} | {}^\n",
                "",
                " ".repeat(col.saturating_sub(1)),
                w = width
            ));
        }
        if let Some(h) = &self.help {
            s.push_str(&format!("{:>w$} = help: {h}\n", "", w = width));
        }
        s
    }
}
