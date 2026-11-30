//! The page: `document`, elements, and listeners.
//!
//! Only a part of the DOM is supported, under its real names.

mod document;
mod helpers;
mod methods;
mod parts;
mod properties;
mod queries;
mod timers;

pub(crate) use document::*;
pub(crate) use helpers::*;
pub(crate) use parts::*;
pub(crate) use properties::*;
