//! Turns tsrs source text into our own syntax tree, rejecting anything unsupported.

pub mod ast;
mod diagnostic;
mod expressions;
mod lower;
mod modules;
mod namespaces;
mod parse;
mod private_names;
mod scope;
mod statements;
mod types;

pub use diagnostic::Diagnostic;
pub use modules::{Failure, Found, SourceText};
pub use parse::{Parsed, parse, parse_files};
