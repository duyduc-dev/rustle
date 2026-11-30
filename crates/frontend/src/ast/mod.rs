//! Our own syntax tree: only what tsrs supports, with names already resolved.

mod console;
mod dom;
mod expressions;
mod math;
mod operators;
mod program;
mod statements;
mod types;

pub use console::*;
pub use dom::*;
pub use expressions::*;
pub use math::*;
pub use operators::*;
pub use program::*;
pub use statements::*;
pub use types::*;
