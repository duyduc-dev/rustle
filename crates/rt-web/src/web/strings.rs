//! Copying strings to and from JavaScript.

use crate::__rt::Str;

pub(super) fn str_from_js(value: js_sys::JsString) -> Str {
    // The quick conversion turns unpaired surrogates into U+FFFD. Only if that
    // character shows up is the exact, slower copy needed.
    let text = String::from(&value);
    if text.contains('\u{FFFD}') {
        Str::from_units(value.iter().collect())
    } else {
        Str::new(&text)
    }
}

pub(super) fn str_to_js(value: &Str) -> js_sys::JsString {
    match String::from_utf16(value.units()) {
        Ok(text) => js_sys::JsString::from(text.as_str()),
        // Unpaired surrogates: pass the code units, a limited number per call.
        Err(_) => value
            .units()
            .chunks(4096)
            .fold(js_sys::JsString::from(""), |joined, chunk| {
                joined.concat(&js_sys::JsString::from_char_code(chunk))
            }),
    }
}
