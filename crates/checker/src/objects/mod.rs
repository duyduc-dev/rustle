//! Interfaces, classes and objects.

mod accessors;
mod assign;
mod construction;
mod constructor;
mod declaration;
mod generic_methods;
mod implements;
mod info;
mod literal;
mod members;
mod spread;
mod tagged;

pub(crate) use accessors::*;
pub(crate) use construction::*;
pub(crate) use info::*;
pub(crate) use literal::literal_text;
pub(crate) use tagged::*;
