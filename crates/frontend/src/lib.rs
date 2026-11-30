//! Turns tsrs source text into our own syntax tree, rejecting anything unsupported.

pub mod ast;
mod diagnostic;
mod expressions;
mod lower;
mod parse;
mod scope;
mod statements;
mod types;

pub use diagnostic::Diagnostic;
pub use parse::parse;
