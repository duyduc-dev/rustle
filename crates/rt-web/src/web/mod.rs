//! The browser runtime: DOM elements, listeners, and what happens to them when
//! the program stops.
//!
//! `tsrs build` copies these files into the crates it generates, as `__web/`. So
//! they refer to each other through `super`, and a new file must be added to the
//! list in `crates/cli/src/compile/runtime/`.
// A program uses only some of the runtime.
#![allow(unused_imports)]

mod attributes;
mod calls;
mod classes;
mod document;
mod element;
mod events;
mod focus;
mod inputs;
mod layout;
mod markup;
mod pending;
mod query;
mod relations;
mod shim;
mod storage;
mod style;
mod text;
mod timers;
mod tree;
mod weak;

// What the modules share among themselves, reached as `super::name`.
use crate::__js::{str_from_js, str_to_js};
use calls::*;
use pending::*;
use query::input;
use shim::*;

pub use calls::*;
pub use document::*;
pub use element::*;
pub use events::{KeyboardEvent, SubmitEvent};
pub use layout::DOMRect;
pub use pending::*;
pub use query::*;
pub use storage::*;
pub use timers::*;
pub use weak::WeakElement;
