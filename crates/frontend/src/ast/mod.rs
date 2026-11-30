//! Our own syntax tree: only what tsrs supports, with names already resolved.

mod dom;
mod expressions;
mod operators;
mod program;
mod statements;
mod types;

pub use dom::*;
pub use expressions::*;
pub use operators::*;
pub use program::*;
pub use statements::*;
pub use types::*;
