//! `console`: values are copied into JavaScript values, which the browser's
//! console then shows as it shows any other.
//!
//! `tsrs build` copies these files into the crates it generates, as
//! `__console/`. So they refer to each other through `super`, and a new file must
//! be added to the list in `crates/cli/src/compile/runtime.rs`.

// A program uses only some of the runtime.
#![allow(unused_imports, dead_code)]

mod call;
mod collections;
mod copier;
mod method;
mod objects;
mod shim;
mod values;

use shim::*;

pub use call::*;
pub use copier::*;
pub use method::*;
pub use objects::*;
pub use values::*;
pub use wasm_bindgen::JsValue;
