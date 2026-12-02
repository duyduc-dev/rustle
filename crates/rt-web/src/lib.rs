//! The tsrs browser runtime. The code is in `web/`, which `tsrs build` copies
//! into generated crates. This file only builds it as part of the workspace, so
//! that it is formatted, linted and type-checked.

/// Generated crates have the core runtime as `mod __rt`. This is the same here.
mod __rt {
    pub use tsrs_rt_core::{Array, Same, Str, collect_if_needed};
}

/// And the strings for JavaScript as `mod __js`.
mod __js {
    pub use tsrs_rt_js::{str_from_js, str_to_js};
}

mod web;

pub use web::*;
