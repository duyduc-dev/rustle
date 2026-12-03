//! Interfaces and classes, which become structs.

mod casts;
mod collect;
mod members;
mod spread;
mod structs;
mod traits;

pub(crate) use casts::any_method;
pub(crate) use structs::*;
pub(crate) use traits::{TraitInfo, literal_struct};
