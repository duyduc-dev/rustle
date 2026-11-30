//! `console.log` itself.

use super::__tsrs_log;
use super::Copier;
use super::Log;

/// `console.log(a, b, ...)`
// `&dyn Log` is a reference to a value of any type that implements `Log`, like a
// parameter typed with an interface in TS.
pub fn log(values: &[&dyn Log]) {
    let mut copier = Copier::default();
    let copies = js_sys::Array::new();
    for value in values {
        copies.push(&value.copy(&mut copier));
    }
    copier.finish();
    __tsrs_log(&copies);
}
