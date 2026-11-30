//! Error messages, with their place in the source.

use std::fmt;

use crate::ast::Pos;

/// An error that points at a place in the source file.
#[derive(Debug, Clone, PartialEq)]
pub struct Diagnostic {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub message: String,
    /// A suggestion for fixing the error.
    pub help: Option<String>,
}

impl Diagnostic {
    pub fn new(file: &str, pos: Pos, message: impl Into<String>) -> Self {
        Diagnostic {
            file: file.to_string(),
            line: pos.line,
            column: pos.column,
            message: message.into(),
            help: None,
        }
    }

    pub fn with_help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// The message followed by the source line, a caret under the column and
    /// the help text, if any.
    pub fn render(&self, source: &str) -> String {
        self.render_with(source.lines().nth(self.line - 1))
    }

    /// `render` for many errors. The file is split into lines only once, so the
    /// time does not grow with errors times file size.
    pub fn render_all(errors: &[Diagnostic], source: &str) -> Vec<String> {
        let lines: Vec<&str> = source.lines().collect();
        errors
            .iter()
            .map(|error| error.render_with(lines.get(error.line - 1).copied()))
            .collect()
    }

    fn render_with(&self, source_line: Option<&str>) -> String {
        let mut out = self.to_string();
        let number = self.line.to_string();
        let margin = " ".repeat(number.len());
        if let Some(text) = source_line {
            // Tabs are copied so the caret lines up however wide they are shown.
            let padding: String = text
                .chars()
                .take(self.column - 1)
                .map(|c| if c == '\t' { '\t' } else { ' ' })
                .collect();
            out.push_str(&format!("\n  {number} | {text}\n  {margin} | {padding}^"));
        }
        if let Some(help) = &self.help {
            out.push_str(&format!("\n  {margin} = help: {help}"));
        }
        out
    }
}

// `Display` is the trait behind `{}` in format strings, like `toString()` in TS.
impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}:{}: error: {}",
            self.file, self.line, self.column, self.message
        )
    }
}

/// Converts byte offsets (what the parser reports) into line and column numbers.
pub(crate) struct LineIndex {
    file: String,
    source: String,
    /// Byte offset at which each line begins.
    line_starts: Vec<usize>,
}

impl LineIndex {
    pub(crate) fn new(file: &str, source: &str) -> Self {
        let mut line_starts = vec![0];
        for (offset, byte) in source.bytes().enumerate() {
            if byte == b'\n' {
                line_starts.push(offset + 1);
            }
        }
        LineIndex {
            file: file.to_string(),
            source: source.to_string(),
            line_starts,
        }
    }

    /// The line and column of a byte offset.
    pub(crate) fn position(&self, offset: usize) -> Pos {
        // Counts the lines that start at or before the offset (binary search).
        let line = self.line_starts.partition_point(|&start| start <= offset);
        let line_start = self.line_starts[line - 1];
        // Columns count characters, not bytes.
        let column = self
            .source
            .get(line_start..offset)
            .map_or(0, |text| text.chars().count())
            + 1;
        Pos { line, column }
    }

    pub(crate) fn diagnostic(&self, offset: usize, message: impl Into<String>) -> Diagnostic {
        Diagnostic::new(&self.file, self.position(offset), message)
    }
}
