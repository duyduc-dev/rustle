//! Passing strings and arrays to and from JavaScript, for exports, the page and
//! `localeCompare`.
//!
//! `tsrs build` copies these files into the crates it generates, as `__js/`. So
//! they refer to each other through `super`, and a new file must be added to the
//! list in `crates/cli/src/compile/runtime/`.
// A program uses only some of it.
#![allow(dead_code, unused_imports)]

mod arrays;
mod date;
mod items;
mod regexp;
mod strings;

pub use arrays::*;
pub use date::*;
pub use items::*;
pub use regexp::*;
pub use strings::*;
