//! Our own syntax tree: only what tsrs supports, with names already resolved.

mod console;
mod dom;
mod expressions;
mod files;
mod math;
mod numbers;
mod operators;
mod program;
mod renamed;
mod statements;
mod substitute;
mod types;

pub use console::*;
pub use dom::*;
pub use expressions::*;
pub use files::*;
pub use math::*;
pub use numbers::*;
pub use operators::*;
pub use program::*;
pub use renamed::*;
pub use statements::*;
pub use substitute::{instance, substituted};
pub use types::*;
