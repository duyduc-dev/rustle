//! Narrowing: what a variable can still hold at each point.

mod combine;
mod facts;
mod flow;
mod globals;
mod kind_facts;
mod kinds;

pub(crate) use combine::*;
pub(crate) use facts::*;
pub(crate) use flow::*;
pub(crate) use globals::*;
pub(crate) use kinds::*;
