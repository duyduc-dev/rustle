//! Turns the checked tree into Rust source text, using plain string building.

mod closures;
mod console;
mod dom;
mod expressions;
mod functions;
mod generator;
mod helpers;
mod math_helpers;
mod names;
mod needs;
mod number_switch;
mod objects;
mod program;
mod recursion;
mod statements;
mod stops;
mod switch;
mod text_switch;
mod throws;
mod types;
mod unions;
mod walk;

pub use names::rust_name;
pub use program::{Generated, generate};
pub use stops::stops_module;
