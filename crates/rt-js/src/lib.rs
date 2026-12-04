//! The tsrs runtime that passes values to JavaScript. The code is in `js/`, which
//! `tsrs build` copies into generated crates. This file only builds it as part of
//! the workspace, so that it is formatted, linted and type-checked.

/// Generated crates have the core runtime as `mod __rt`. This is the same here.
mod __rt {
    pub use tsrs_rt_core::{Array, Error, Str};
}

mod js;

pub use js::*;
