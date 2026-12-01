//! The `import` declarations of a file.

use oxc_ast::ast::{self as js, Statement};

/// What one `import` declaration asks for.
pub(crate) struct Request {
    /// The text between the quotes.
    pub(crate) specifier: String,
    /// Where that text is.
    pub(crate) offset: u32,
    /// Written `import type`: the other file is not run for it.
    pub(crate) type_only: bool,
}

/// One for each `import` declaration, in the order written.
pub(crate) fn requests(program: &js::Program) -> Vec<Request> {
    program
        .body
        .iter()
        .filter_map(|statement| {
            let Statement::ImportDeclaration(node) = statement else {
                return None;
            };
            Some(Request {
                // Empty for text that is no valid string, which names no file.
                specifier: node.source.value.as_str().unwrap_or_default().to_string(),
                offset: node.source.span.start,
                // `import { type A }` still runs the other file, as it does in
                // Node.
                type_only: node.import_kind.is_type(),
            })
        })
        .collect()
}
