//! `localStorage` and `sessionStorage`.

use super::describe;
use super::str_from_js;
use super::str_to_js;
use crate::__rt::Str;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(inline_js = r#"
function area(session) { return session ? sessionStorage : localStorage; }
export function __tsrs_store_get(session, key) { return area(session).getItem(key); }
export function __tsrs_store_set(session, key, value) { area(session).setItem(key, value); }
export function __tsrs_store_remove(session, key) { area(session).removeItem(key); }
export function __tsrs_store_clear(session) { area(session).clear(); }
"#)]
extern "C" {
    #[wasm_bindgen(catch)]
    fn __tsrs_store_get(
        session: bool,
        key: js_sys::JsString,
    ) -> Result<Option<js_sys::JsString>, JsValue>;
    #[wasm_bindgen(catch)]
    fn __tsrs_store_set(
        session: bool,
        key: js_sys::JsString,
        value: js_sys::JsString,
    ) -> Result<(), JsValue>;
    #[wasm_bindgen(catch)]
    fn __tsrs_store_remove(session: bool, key: js_sys::JsString) -> Result<(), JsValue>;
    #[wasm_bindgen(catch)]
    fn __tsrs_store_clear(session: bool) -> Result<(), JsValue>;
}

/// `localStorage.getItem(key)`, or `sessionStorage` when `session`. The browser
/// may refuse the storage altogether, and that stops the program, as it throws in JS.
#[track_caller]
pub fn storage_get(session: bool, key: &Str) -> Option<Str> {
    match __tsrs_store_get(session, str_to_js(key)) {
        Ok(found) => found.map(str_from_js),
        Err(error) => panic!("{}", describe(&error)),
    }
}

/// `localStorage.setItem(key, value)`. A full storage stops the program.
#[track_caller]
pub fn storage_set(session: bool, key: &Str, value: &Str) {
    if let Err(error) = __tsrs_store_set(session, str_to_js(key), str_to_js(value)) {
        panic!("{}", describe(&error));
    }
}

/// `localStorage.removeItem(key)`
#[track_caller]
pub fn storage_remove(session: bool, key: &Str) {
    if let Err(error) = __tsrs_store_remove(session, str_to_js(key)) {
        panic!("{}", describe(&error));
    }
}

/// `localStorage.clear()`
#[track_caller]
pub fn storage_clear(session: bool) {
    if let Err(error) = __tsrs_store_clear(session) {
        panic!("{}", describe(&error));
    }
}
