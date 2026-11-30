//! Statements.

mod assign;
mod branches;
mod declare;
mod dispatch;
mod for_of;
mod jumps;
mod loops;
mod simple;

pub(crate) use assign::*;
pub(crate) use jumps::*;
