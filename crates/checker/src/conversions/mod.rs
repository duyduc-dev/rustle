//! Making a value fit the type that is wanted.

mod coalesce;
mod convert;
mod elements;
mod expect;
mod fallback;
mod nullable;
mod unions;

pub(crate) use convert::*;
pub(crate) use elements::*;
pub(crate) use nullable::*;
pub(crate) use unions::*;
