//! The type checker.
//!
//! Goal: whatever it accepts, `rustc` accepts too. A `rustc` error in generated
//! code is a bug in tsrs.
//!
//! Errors are collected rather than returned at once, so one run reports them
//! all. A check that fails records an error and returns `None`. Whoever uses
//! that result gives up quietly (with `?`), so one mistake is reported once.

mod closures;
mod conversions;
mod diagnostics;
mod dom;
mod expressions;
mod functions;
mod inference;
mod narrow;
mod objects;
mod program;
mod state;
mod statements;
mod switch;
mod type_name;
pub mod typed;

pub use program::check;
pub use type_name::type_name;
