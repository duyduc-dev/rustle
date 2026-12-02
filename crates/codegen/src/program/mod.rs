//! The generated file as a whole.

mod enum_names;
mod generate;
mod globals;
mod header;
mod helper_functions;
mod marks;
mod output;
mod setup;

pub(crate) use enum_names::enum_name_function;
pub use generate::*;
pub(crate) use marks::*;
pub use output::*;
