//! What code generation gives back.

use tsrs_checker::typed::Files;

/// The content of one generated `.rs` file.
pub struct Generated {
    pub rust: String,
    /// The file uses the runtime library, as `mod __rt`.
    pub needs_runtime: bool,
    /// The file uses the page: the browser runtime, as `mod __web`.
    pub needs_web: bool,
    /// The file prints: the console runtime, as `mod __console`.
    pub needs_console: bool,
    /// The file calls JavaScript through the `js_sys` library.
    pub needs_js: bool,
    /// The crate needs `__js`, which passes strings to JavaScript.
    pub needs_js_runtime: bool,
    /// The file uses `mod __stops`: it has exports, or variables at the top.
    pub has_stops: bool,
    /// The file has variables at the top, which are given values on loading.
    pub has_globals: bool,
    /// Pairs of (line in `rust`, line in the source), ordered by the first.
    pub source_lines: Vec<(u32, u32)>,
    /// The source files, which say what each of those source lines means.
    pub files: Files,
    /// The line of `rust` where the helper functions start, which come from no
    /// line of the source.
    pub(crate) helpers_line: u32,
}

impl Generated {
    /// The source line behind a line of `rust`, if there is one.
    pub fn source_line(&self, rust_line: u32) -> Option<u32> {
        if rust_line >= self.helpers_line {
            return None;
        }
        // The number of entries at or before this line.
        let before = self
            .source_lines
            .partition_point(|&(line, _)| line <= rust_line);
        Some(self.source_lines.get(before.checked_sub(1)?)?.1)
    }
}
