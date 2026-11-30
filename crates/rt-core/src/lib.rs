//! The tsrs runtime library: what generated code needs beyond plain Rust.
//!
//! `tsrs build` copies these files into the crates it generates, where this one
//! becomes `__rt/mod.rs`. So the modules refer to each other through `super`, and
//! a new file must be added to the list in `crates/cli/src/compile/runtime.rs`.
// A program uses only some of the library.
#![allow(dead_code, unused_imports)]

mod array;
mod array_iter;
mod array_methods;
mod captured;
mod chained;
mod field;
mod index;
mod release;
mod string;
mod string_case;
mod string_edit;
mod string_methods;
mod string_order;
mod string_search;
mod string_split;
mod string_traits;

pub use array::*;
pub use array_iter::*;
pub use captured::*;
pub use chained::*;
pub use field::*;
pub use index::*;
pub use release::*;
pub use string::*;

#[cfg(test)]
mod tests;
