//! Source that must be rejected, with the position and message we report.

mod abstract_classes;
mod array_assignment;
mod array_fill;
mod call_signatures;
mod comma;
mod const_functions;
mod declarations;
mod default_inferred;
mod enums;
mod error_classes;
mod generic_arrows;
mod generic_defaults;
mod generic_implements;
mod generic_inline;
mod generic_keys;
mod globals;
mod index_signature;
mod intersection;
mod keyof;
mod labels;
mod modules;
mod names;
mod nested_functions;
mod never_fn;
mod nullish_assign;
mod object_assign;
mod or_assign;
mod page;
mod private_names;
mod reporting;
mod static_accessors;
mod static_blocks;
mod statics;
mod switch_true;
mod syntax;
mod syntax_last;
mod syntax_more;
mod tag_names;
mod this_type;
mod types;
mod utility_types;

use tsrs_frontend::parse;

/// Checks the whole `file:line:col: error: message` line.
pub(crate) fn expect_error(source: &str, expected: &str) {
    match parse("t.ts", source) {
        Ok(_) => panic!("expected an error for:\n{source}"),
        Err(diagnostic) => assert_eq!(diagnostic.to_string(), expected, "source:\n{source}"),
    }
}

/// Wraps statements in a function and checks only the message.
pub(crate) fn expect_body_error(body: &str, message: &str) {
    let source = format!("function f(n: number): void {{\n{body}\n}}");
    match parse("t.ts", &source) {
        Ok(_) => panic!("expected an error for:\n{source}"),
        Err(diagnostic) => assert_eq!(diagnostic.message, message, "source:\n{source}"),
    }
}

/// The message for a file that must be rejected.
pub(crate) fn message(source: &str) -> String {
    match parse("t.ts", source) {
        Ok(_) => panic!("expected an error for:\n{source}"),
        Err(diagnostic) => diagnostic.message,
    }
}
