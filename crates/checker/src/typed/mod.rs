//! The typed tree: what the checker produces and `codegen` consumes.
//!
//! It looks like the parsed tree, with two differences: every expression knows
//! its type, and every type conversion is written out as its own node. Because
//! `codegen` only accepts these types, unchecked code cannot reach it.

mod collections;
mod expr;
mod expressions;
mod lists;
mod program;
mod statements;
mod strings;
mod whole;

pub use collections::*;
pub use expr::*;
pub use expressions::*;
pub use lists::*;
pub use program::*;
pub use statements::*;
pub use strings::*;
pub use tsrs_frontend::ast::{
    Access, Adding, AssignOp, BinaryOp, ConsoleMethod, DomOp, ElementProperty, EnumDecl, EnumValue,
    EventKind, Files, KeyFlag, MathFn, Nothing, NumberFn, RectPart, Renamed, StorageAction, Type,
    UnaryOp,
};
