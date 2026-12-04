//! Strings, which both sides keep as UTF-16: the code units are passed as they
//! are, unpaired surrogates included.

use crate::__rt::Str;
use wasm_bindgen::prelude::*;

// JavaScript that is shipped next to the Wasm. A `&[u16]` arrives as a view of
// the Wasm memory, which JavaScript reads or fills in place.
#[wasm_bindgen(inline_js = r#"
// A call takes a limited number of arguments, so a long string is made in pieces.
export function __tsrs_string(units) {
  if (units.length <= 8192) return String.fromCharCode.apply(null, units);
  let all = '';
  for (let i = 0; i < units.length; i += 8192) {
    all += String.fromCharCode.apply(null, units.subarray(i, i + 8192));
  }
  return all;
}
export function __tsrs_read(text, units) {
  for (let i = 0; i < units.length; i++) units[i] = text.charCodeAt(i);
}
export function __tsrs_number_locale(n, locale) {
  return n.toLocaleString(locale === undefined ? undefined : __tsrs_string(locale));
}
export function __tsrs_locale_compare(a, b) {
  return __tsrs_string(a).localeCompare(__tsrs_string(b));
}
"#)]
extern "C" {
    fn __tsrs_string(units: &[u16]) -> js_sys::JsString;
    fn __tsrs_read(text: &js_sys::JsString, units: &mut [u16]);
    fn __tsrs_locale_compare(a: &[u16], b: &[u16]) -> f64;
    fn __tsrs_number_locale(n: f64, locale: Option<Vec<u16>>) -> js_sys::JsString;
}

/// Copies a `Str` into a JavaScript string.
pub fn str_to_js(value: &Str) -> js_sys::JsString {
    __tsrs_string(value.units())
}

/// Copies a JavaScript string into a `Str`.
pub fn str_from_js(value: js_sys::JsString) -> Str {
    let mut units = vec![0; value.length() as usize];
    __tsrs_read(&value, &mut units);
    Str::from_units(units)
}

/// `encodeURIComponent(text)` and the other three, as the host answers them. For a
/// malformed text the host throws a `URIError`, which is given back as an `Error`
/// that a `try` can catch.
#[track_caller]
pub fn uri_function(name: &str, value: &Str) -> Result<Str, crate::__rt::Error> {
    let global = js_sys::global();
    let function = js_sys::Reflect::get(&global, &JsValue::from_str(name)).unwrap_or_default();
    let function: js_sys::Function = function.unchecked_into();
    match function.call1(&global, &str_to_js(value)) {
        Ok(result) => Ok(str_from_js(result.unchecked_into())),
        Err(thrown) => {
            let message = match thrown.dyn_ref::<js_sys::Error>() {
                Some(error) => str_from_js(error.message()),
                None => Str::new("URI malformed"),
            };
            Err(crate::__rt::Error::new("URIError", message))
        }
    }
}

/// A string given to an exported function. JavaScript may pass something else.
#[track_caller]
pub fn argument(value: js_sys::JsString) -> Str {
    if !value.is_string() {
        panic!("expected a string");
    }
    str_from_js(value)
}

/// `n.toLocaleString(locale)`: the host knows how a language writes numbers.
pub fn number_locale(n: f64, locale: Option<&Str>) -> Str {
    let locale = locale.map(|text| text.units().to_vec());
    str_from_js(__tsrs_number_locale(n, locale))
}

/// `a.localeCompare(b)`. Only the browser knows the rules of the user's
/// language.
pub fn locale_compare(a: &Str, b: &Str) -> f64 {
    __tsrs_locale_compare(a.units(), b.units())
}
