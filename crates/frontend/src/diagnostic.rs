//! Error messages, with their place in the source.

use std::collections::HashMap;
use std::fmt;

use crate::ast::Pos;
use crate::modules::SourceText;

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

    /// `render_all` for the errors of a program of many files.
    pub fn render_files(errors: &[Diagnostic], sources: &[SourceText]) -> Vec<String> {
        let files: HashMap<&str, Vec<&str>> = sources
            .iter()
            .map(|source| (source.path.as_str(), source.text.lines().collect()))
            .collect();
        errors
            .iter()
            .map(|error| {
                let line = files
                    .get(error.file.as_str())
                    .and_then(|lines| lines.get(error.line - 1));
                error.render_with(line.copied())
            })
            .collect()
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
    /// How many lines the files before this one have.
    lines_before: usize,
}

impl LineIndex {
    pub(crate) fn new(file: &str, source: &str, lines_before: usize) -> Self {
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
            lines_before,
        }
    }

    pub(crate) fn line_count(&self) -> usize {
        self.line_starts.len()
    }

    /// The line and column of a byte offset, with lines counted through all the
    /// files.
    pub(crate) fn position(&self, offset: usize) -> Pos {
        let Pos { line, column } = self.local_position(offset);
        Pos {
            line: self.lines_before + line,
            column,
        }
    }

    /// The line and column of a byte offset within this file.
    fn local_position(&self, offset: usize) -> Pos {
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
        // An error names the file, so its line is counted within it.
        Diagnostic::new(&self.file, self.local_position(offset), message)
    }
}
