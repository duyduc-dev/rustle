//! How a build is made.

/// How the Wasm is compiled.
// An `enum` without data is like a TS union of string literals.
#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    /// Fully optimized. Slower to build.
    Release,
    /// Without the slowest optimizations: for working on a program.
    Quick,
}

/// How much to say while building.
#[derive(Clone, Copy, PartialEq)]
pub enum Output {
    Everything,
    /// Only what went wrong.
    Problems,
}
