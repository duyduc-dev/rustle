//! Types: annotations, and the interfaces, classes and `type` names of a file.

mod abstract_members;
mod accessors;
mod aliases;
mod annotations;
mod classes;
mod collections;
mod derived;
mod heritage;
mod inline;
mod keys;
mod objects;
mod register;
mod reserved;
mod signatures;
mod subclass;
mod tuples;
mod unions;

pub(crate) use aliases::without_null;
pub(crate) use annotations::{ERRORS, count, page_type};
pub(crate) use derived::Derived;
pub(crate) use keys::KeyNames;
pub(crate) use objects::*;
pub(crate) use register::*;
pub(crate) use reserved::*;
pub(crate) use signatures::{is_signature_alias, sole_call_signature, sole_index_signature};
