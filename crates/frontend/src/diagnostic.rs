use std::fmt;

/// An error that points at a place in the source file.
#[derive(Debug, Clone, PartialEq)]
pub struct Diagnostic {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub message: String,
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

    /// 1-based line number of a byte offset.
    pub(crate) fn line(&self, offset: usize) -> usize {
        // Counts the lines that start at or before the offset (binary search).
        self.line_starts.partition_point(|&start| start <= offset)
    }

    pub(crate) fn diagnostic(&self, offset: usize, message: impl Into<String>) -> Diagnostic {
        let line = self.line(offset);
        let line_start = self.line_starts[line - 1];
        // Columns count characters, not bytes.
        let column = self
            .source
            .get(line_start..offset)
            .map_or(0, |text| text.chars().count())
            + 1;
        Diagnostic {
            file: self.file.clone(),
            line,
            column,
            message: message.into(),
        }
    }
}
