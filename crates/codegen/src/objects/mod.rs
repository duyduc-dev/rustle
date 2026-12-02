//! Interfaces and classes, which become structs.

mod collect;
mod members;
mod spread;
mod structs;
mod traits;

pub(crate) use structs::*;
pub(crate) use traits::{TraitInfo, literal_struct};
