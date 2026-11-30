//! Finds the places where generated code could overflow the stack.

mod calls;
mod graph;
mod memory;
mod types;

pub(crate) use calls::*;
pub(crate) use graph::*;
pub(crate) use memory::*;
pub(crate) use types::*;
