//! Converts oxc's syntax tree into ours ("lowering").
//!
//! This is also where unsupported syntax is rejected and where every name is
//! resolved to its declaration. Types are checked later, by `tsrs-checker`.
//!
//! oxc's types carry a lifetime (`Statement<'a>`): the compiler's way of
//! tracking that a node borrows from the arena and must not outlive it. We only
//! borrow nodes while converting them, so Rust infers every lifetime here and
//! none has to be written.

mod const_functions;
mod default_export;
pub(crate) mod defaults;
mod early_calls;
mod enums;
mod export_lists;
mod exports;
mod function_body;
mod functions;
mod globals;
mod imports;
mod inherit;
mod initializer;
mod lowerer;
mod program;
mod reserved;
mod returns_value;
mod setup;
mod statics;
mod top_level;

pub(crate) use const_functions::*;
pub(crate) use early_calls::*;
pub(crate) use function_body::*;
pub(crate) use functions::*;
pub(crate) use lowerer::*;
pub(crate) use program::*;
pub(crate) use reserved::*;
pub(crate) use returns_value::returns_value;
pub(crate) use statics::*;
pub(crate) use top_level::*;
