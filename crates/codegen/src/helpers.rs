//! Rust text of the small functions that a generated file may need.

/// `toI32(x)` in the generated code.
pub(crate) const TO_I32: &str = "
/// `toI32(x)`: drops the fraction. Stops if the result does not fit in an `i32`.
#[track_caller]
fn __to_i32(value: f64) -> i32 {
    let whole = value.trunc();
    // `NaN` fails both comparisons.
    if whole >= -2147483648.0 && whole <= 2147483647.0 {
        whole as i32
    } else {
        panic!(\"toI32: {value} does not fit in an i32\");
    }
}
";

/// Guards `i32` parameters of exported functions.
pub(crate) const EXACT_I32: &str = "
/// Checks a number arriving from JavaScript: it must already be an exact `i32`.
#[track_caller]
fn __exact_i32(value: f64) -> i32 {
    if value.fract() == 0.0 && value >= -2147483648.0 && value <= 2147483647.0 {
        value as i32
    } else {
        panic!(\"expected an i32, got {value}\");
    }
}
";

/// Division that gives `NaN` for zero by zero, as it must.
pub(crate) const DIV: &str = "
/// `a / b` where `a` may be zero.
///
/// Works around a compiler bug (LLVM 23, issue 246503) that turns `c * (0.0 / b)`
/// into zero even when `b` is zero and the answer is `NaN`. `black_box` hides `a`
/// from the optimizer, which prevents that rewrite.
#[inline(always)]
fn __div(a: f64, b: f64) -> f64 {
    std::hint::black_box(a) / b
}
";

/// `%` on two `number` values.
pub(crate) const REM: &str = "
/// `a % b`.
///
/// Wasm has no instruction for the remainder of two floats, so Rust's `%` calls a
/// slow library routine. For whole numbers, the usual case, the integer
/// instruction gives the same answer many times faster.
#[inline(always)]
fn __rem(a: f64, b: f64) -> f64 {
    let (x, y) = (a as i64, b as i64);
    // Only whole numbers survive the round trip. `i64::MAX` is excluded because
    // floats too large to fit become it, and it converts back to 2^63.
    if x as f64 == a && y as f64 == b && x != i64::MAX && y != i64::MAX {
        // `None` for `% 0`, and for the one case whose quotient overflows.
        if let Some(remainder) = x.checked_rem(y) {
            // The sign follows `a`, also for zero: `-4 % 2` is `-0`.
            return (remainder as f64).copysign(a);
        }
    }
    a % b
}
";

/// Guards recursive functions.
pub(crate) const STACK_CHECK: &str = "
/// Stops a runaway recursion while there is still room to report it.
///
/// Rust keeps some local values on a stack inside the Wasm memory, which grows
/// downwards. The address of a local shows how far down it has come. Overflowing
/// it would leave the module unusable.
#[inline(always)]
#[track_caller]
fn __stack_check() {
    let here = 0u8;
    if (std::hint::black_box(&here) as *const u8 as usize) < 64 * 1024 {
        panic!(\"recursion is too deep\");
    }
}
";

/// `===` between objects that may be null.
pub(crate) const SAME: &str = "
/// `a === b`: both null, or the very same object.
fn __same<T>(a: &Option<Rc<T>>, b: &Option<Rc<T>>) -> bool {
    a.as_ref().map(Rc::as_ptr) == b.as_ref().map(Rc::as_ptr)
}
";

/// Moves strings between JavaScript and `Str`.
pub(crate) const STR_FROM_JS: &str = "
/// Copies a JavaScript string into a `Str`.
#[track_caller]
fn __str_from_js(value: js_sys::JsString) -> Str {
    if !value.is_string() {
        panic!(\"expected a string\");
    }
    // The quick conversion turns unpaired surrogates into U+FFFD. Only if that
    // character shows up is the exact, slower copy needed.
    let text = String::from(&value);
    if text.contains('\\u{FFFD}') {
        Str::from_units(value.iter().collect())
    } else {
        Str::new(&text)
    }
}
";

pub(crate) const ONE_OF: &str = "
/// Checks a string arriving from JavaScript: it must be one of those its type
/// allows.
#[track_caller]
fn __one_of(value: Str, texts: &[&str]) -> Str {
    if value.which(texts) == texts.len() {
        panic!(\"expected one of {texts:?}\");
    }
    value
}
";

pub(crate) const THROW: &str = "
/// `throw new Error(message)`: nothing can catch it, so the program stops. `!`
/// says that this function never returns.
#[track_caller]
fn __throw(error: &str, message: &Str) -> ! {
    panic!(\"{error}: {}\", String::from_utf16_lossy(message.units()));
}
";

pub(crate) const LOCALE_COMPARE: &str = "
/// `a.localeCompare(b)`. Only the browser knows the rules of the user's
/// language, so both strings are copied to JavaScript.
fn __locale_compare(a: &Str, b: &Str) -> f64 {
    // JavaScript written here and shipped next to the Wasm. `units` is a view
    // of the Wasm memory. A call takes a limited number of arguments, so a long
    // string is made in pieces.
    #[wasm_bindgen::prelude::wasm_bindgen(inline_js = r#\"
        function text(units) {
            if (units.length <= 8192) return String.fromCharCode.apply(null, units);
            let all = '';
            for (let i = 0; i < units.length; i += 8192) {
                all += String.fromCharCode.apply(null, units.subarray(i, i + 8192));
            }
            return all;
        }
        export function __tsrs_locale_compare(a, b) { return text(a).localeCompare(text(b)); }
    \"#)]
    extern \"C\" {
        fn __tsrs_locale_compare(a: &[u16], b: &[u16]) -> f64;
    }
    __tsrs_locale_compare(a.units(), b.units())
}
";

pub(crate) const STR_TO_JS: &str = "
/// Copies a `Str` into a JavaScript string.
fn __str_to_js(value: &Str) -> js_sys::JsString {
    match String::from_utf16(value.units()) {
        Ok(text) => js_sys::JsString::from(text.as_str()),
        // Unpaired surrogates: pass the code units, a limited number per call.
        Err(_) => value
            .units()
            .chunks(4096)
            .fold(js_sys::JsString::from(\"\"), |joined, chunk| {
                joined.concat(&js_sys::JsString::from_char_code(chunk))
            }),
    }
}
";
