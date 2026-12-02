//! Native tests of the runtime library.

mod arrays;
mod release;
mod sorting;
mod strings;

use crate::*;

pub(crate) fn s(text: &str) -> Str {
    Str::new(text)
}
