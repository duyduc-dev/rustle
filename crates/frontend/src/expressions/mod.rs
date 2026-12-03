//! Expressions.

mod access;
mod arguments;
mod array_object;
mod arrows;
mod assertions;
mod calls;
mod conditional;
mod console;
mod dispatch;
mod document;
mod effects;
mod generic_method_calls;
mod json;
mod math;
mod named_calls;
mod names;
mod numbers;
mod object_global;
mod objects;
mod operator_kinds;
mod operators;
mod optional;
mod queries;
mod regexp;
mod statics;
mod unsupported;

pub(crate) use operators::*;
pub(crate) use queries::query_method;
