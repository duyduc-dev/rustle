//! The JavaScript that builds and prints the copies.

use wasm_bindgen::prelude::*;

#[wasm_bindgen(inline_js = r#"
// One class for each class of the program, so that the console shows its name.
const classes = new Map();

export function __tsrs_object(name) {
  if (name === "") return {};
  if (!classes.has(name)) classes.set(name, { [name]: class {} }[name]);
  return new (classes.get(name))();
}

export function __tsrs_set(object, key, value) { object[key] = value; }
// Stands for any function of the program.
export function __tsrs_function() { return () => {}; }
// In the order of `Method` in `method.rs`.
const methods = ["log", "error", "warn", "info", "debug", "trace", "dir", "dirxml", "table",
  "group", "groupCollapsed", "groupEnd", "time", "timeLog", "timeEnd", "count", "countReset", "assert", "clear"];
export function __tsrs_console(method, values) { console[methods[method]](...values); }
"#)]
extern "C" {
    pub(super) fn __tsrs_object(name: &str) -> JsValue;
    pub(super) fn __tsrs_set(object: &JsValue, key: &str, value: &JsValue);
    pub(super) fn __tsrs_function() -> JsValue;
    pub(super) fn __tsrs_console(method: u32, values: &js_sys::Array);
}
