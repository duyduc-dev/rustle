//! `tsrs build`: from a source file to a Wasm package.

mod build;
mod crate_files;
mod manifest;
mod options;
mod page;
mod paths;
mod runtime;
mod sources;
mod translate;
mod values;
mod wasm_pack;

pub use build::build;
pub use options::{Mode, Output};
pub use paths::build_dir;
pub use sources::Sources;
