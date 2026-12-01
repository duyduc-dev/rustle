//! Making a value fit the type that is wanted.

mod ambiguous;
mod asserted;
mod coalesce;
mod convert;
mod defaulted;
mod elements;
mod expect;
mod fallback;
mod nullable;
mod readonly;
mod texts;
mod unions;

pub(crate) use ambiguous::*;
pub(crate) use convert::*;
pub(crate) use elements::*;
pub(crate) use nullable::*;
pub(crate) use readonly::*;
pub(crate) use texts::*;
pub(crate) use unions::*;
