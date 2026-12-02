//! The tsrs runtime library: what generated code needs beyond plain Rust.
//!
//! `tsrs build` copies these files into the crates it generates, where this one
//! becomes `__rt/mod.rs`. So the modules refer to each other through `super`, and
//! a new file must be added to the list in `crates/cli/src/compile/runtime/`.
// A program uses only some of the library.
#![allow(dead_code, unused_imports)]

mod array;
mod captured;
mod chained;
mod error;
mod field;
mod gc;
mod global;
mod hash;
mod index;
mod key;
mod map;
mod number;
mod pool;
mod record;
mod release;
mod same;
mod set;
mod string;
mod table;
mod tuple;
pub mod v8_math;
mod walk;

pub use array::*;
pub use captured::*;
pub use chained::*;
pub use error::*;
pub use field::*;
pub use gc::*;
pub use global::*;
pub use index::*;
pub use key::*;
pub use map::*;
pub use pool::Pool;
pub use record::*;
pub use release::*;
pub use same::*;
pub use set::*;
pub(crate) use string::before_space;
pub use string::*;
pub use tuple::*;
pub use walk::*;

#[cfg(test)]
mod tests;
