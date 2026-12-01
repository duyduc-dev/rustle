//! Statements.

mod assign;
mod branches;
mod declare;
mod dispatch;
mod for_of;
mod jumps;
mod loops;
mod once;
mod simple;

pub(crate) use jumps::*;
pub(crate) use once::*;
