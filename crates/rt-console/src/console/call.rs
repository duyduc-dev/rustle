//! The calls of `console`.

use super::__tsrs_console;
use super::Copier;
use super::Log;
use super::Method;
use crate::__rt::{Array, Str};

/// `console.log(a, b, ...)`, and every other method but `assert`.
// `&dyn Log` is a reference to a value of any type that implements `Log`, like a
// parameter typed with an interface in TS.
pub fn call(method: Method, values: &[&dyn Log]) {
    // `as u32` gives the place of the variant in the `enum`, counted from 0.
    __tsrs_console(method as u32, &copies(values));
}

/// `console.table(data, columns)`
pub fn table(data: &dyn Log, columns: &Array<Str>) {
    call(Method::Table, &[data, columns]);
}

/// `console.assert(condition, a, b, ...)`, which prints only if the condition is
/// false.
pub fn assert(condition: bool, values: &[&dyn Log]) {
    if !condition {
        let arguments = copies(values);
        arguments.unshift(&false.into());
        __tsrs_console(Method::Assert as u32, &arguments);
    }
}

/// The values as JavaScript values.
fn copies(values: &[&dyn Log]) -> js_sys::Array {
    let mut copier = Copier::default();
    let copies = js_sys::Array::new();
    for value in values {
        copies.push(&value.copy(&mut copier));
    }
    copier.finish();
    copies
}
