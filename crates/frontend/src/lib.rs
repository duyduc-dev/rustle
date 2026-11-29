//! Turns tsrs source text into our own syntax tree, rejecting anything unsupported.

pub mod ast;
mod diagnostic;
mod lower;
mod types;

pub use diagnostic::Diagnostic;

use oxc_allocator::Allocator;
use oxc_parser::Parser;
use oxc_span::SourceType;

/// Parses one source file. `file_name` is only used in error messages and in the
/// `// from file.ts:12` comments of the generated code. Types are not checked.
///
/// Stops at the first error.
pub fn parse(file_name: &str, source: &str) -> Result<ast::Program, Diagnostic> {
    // oxc puts its whole syntax tree in this one memory region ("arena") and
    // frees it all at once. The tree cannot outlive it, so we copy what we need
    // into our own tree before this function returns.
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::ts()).parse();

    let positions = diagnostic::LineIndex::new(file_name, source);

    if let Some(error) = parsed.diagnostics.first() {
        let offset = error.labels.iter().next().map_or(0, |label| label.offset());
        return Err(positions.diagnostic(offset as usize, error.message.to_string()));
    }

    lower::lower(file_name, positions, &parsed.program)
}
