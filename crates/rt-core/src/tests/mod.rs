//! Native tests of the runtime library.

mod arrays;
mod case_mapping;
mod cycles;
mod pool;
mod release;
mod sorting;
mod strings;
mod tuples;
mod v8_math;
mod v8_math_cases;

use crate::*;

pub(crate) fn s(text: &str) -> Str {
    Str::new(text)
}
