//! Statements.

mod array_assignment;
mod assignments;
mod compound;
mod declarations;
mod destructure;
mod dispatch;
mod do_while;
mod loops;
mod nested_functions;
mod null_start;
mod pattern_parts;
mod switch;
mod switch_true;
mod throw;

pub(crate) use compound::or_is_nullish;
pub(crate) use destructure::bound_names;
pub(crate) use null_start::plain_type;
