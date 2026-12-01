//! How a function of the program is named where it is used.

use crate::generator::Generator;
use crate::names::rust_name;

impl Generator {
    pub(crate) fn function_path(&self, name: &str) -> String {
        let name_in_rust = rust_name(name);
        // A file that imports a function under another name may have a local
        // variable with the function's own name, which would hide it. `self::`
        // names what the file itself declares.
        if self.aliased.contains(name) {
            format!("self::{name_in_rust}")
        } else {
            name_in_rust
        }
    }
}
