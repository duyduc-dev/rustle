//! The tsrs runtime library: what generated code needs beyond plain Rust.
//!
//! `tsrs build` copies these files into the crates it generates, where this one
//! becomes `__rt/mod.rs`. So the modules refer to each other through `super`, and
//! a new file must be added to the list in `crates/cli/src/compile/runtime/`.
// A program uses only some of the library.
#![allow(dead_code, unused_imports)]

mod array;
mod array_at;
mod array_copy;
mod array_extremes;
mod array_iter;
mod array_join;
mod array_lend;
mod array_methods;
mod array_range;
mod array_search;
mod array_sort;
mod array_splice;
mod array_timsort;
mod captured;
mod chained;
mod error;
mod field;
mod gc;
mod gc_collect;
mod gc_containers;
mod global;
mod hash;
mod index;
mod key;
mod map;
mod number_format;
mod number_parse;
mod record;
mod release;
mod same;
mod set;
mod string;
mod string_at;
mod string_case;
mod string_case_exceptions;
mod string_edit;
mod string_literal;
mod string_methods;
mod string_order;
mod string_search;
mod string_split;
mod string_traits;
mod string_which;
mod table;
pub mod v8_math;
mod walk;

pub use array::*;
pub use array_iter::*;
pub use array_join::*;
pub use captured::*;
pub use chained::*;
pub use error::*;
pub use field::*;
pub use gc::*;
pub use gc_collect::*;
pub use global::*;
pub use index::*;
pub use key::*;
pub use map::*;
pub use record::*;
pub use release::*;
pub use same::*;
pub use set::*;
pub use string::*;
pub(crate) use string_split::before_space;
pub use walk::*;

#[cfg(test)]
mod tests;
