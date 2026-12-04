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

/// Read a `number | null` and the like from JavaScript.
pub(crate) const JS_NUMBER: &str = "
/// A value from JavaScript that must be a number here.
#[track_caller]
fn __js_number(value: JsValue) -> f64 {
    match value.as_f64() {
        Some(number) => number,
        None => panic!(\"expected a number\"),
    }
}
";

pub(crate) const JS_BOOLEAN: &str = "
/// A value from JavaScript that must be a boolean here.
#[track_caller]
fn __js_boolean(value: JsValue) -> bool {
    match value.as_bool() {
        Some(boolean) => boolean,
        None => panic!(\"expected a boolean\"),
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

/// `%` on two values that are whole by the way they are written.
pub(crate) const WHOLE_REM: &str = "
/// `a % b` for whole numbers, where `b` is not zero.
#[inline(always)]
fn __whole_rem(a: i64, b: i64) -> f64 {
    let remainder = a % b;
    // The sign follows `a`, also for zero: `-4 % 2` is `-0`.
    if remainder == 0 && a < 0 {
        -0.0
    } else {
        remainder as f64
    }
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
        // The engine's own stack may run out while the panic is being reported,
        // and Rust could then report nothing more in this instance. So ask for a
        // fresh one first.
        wasm_bindgen::handler::schedule_reinit();
        panic!(\"recursion is too deep\");
    }
}
";

/// `===` between objects that may be null.
pub(crate) const SAME: &str = "
/// `a === b`: both null, or the very same object.
fn __same<T: ?Sized>(a: &Option<Rc<T>>, b: &Option<Rc<T>>) -> bool {
    a.as_ref().map(|r| Rc::as_ptr(r) as *const ()) == b.as_ref().map(|r| Rc::as_ptr(r) as *const ())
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

pub(crate) const RETHROW: &str = "
/// An error that nothing caught stops the program, at the place that made it.
fn __rethrow(error: &Error) -> ! {
    __stops::thrown_at(error.line);
    panic!(
        \"{}: {}\",
        String::from_utf16_lossy(error.name().units()),
        String::from_utf16_lossy(error.message.units())
    );
}
";

pub(crate) const JS_ERROR: &str = "
/// An error that nothing caught, as the exception that the JavaScript caller gets.
fn __js_error(error: &Error) -> JsValue {
    let made: JsValue = match error.name {
        \"RangeError\" => js_sys::RangeError::new(\"\").into(),
        \"TypeError\" => js_sys::TypeError::new(\"\").into(),
        \"SyntaxError\" => js_sys::SyntaxError::new(\"\").into(),
        \"EvalError\" => js_sys::EvalError::new(\"\").into(),
        \"URIError\" => js_sys::UriError::new(\"\").into(),
        _ => js_sys::Error::new(\"\").into(),
    };
    let _ = js_sys::Reflect::set(&made, &JsValue::from_str(\"message\"), &__js::str_to_js(&error.message));
    // An object of a class that extends `Error` may have its own `name`.
    if error.custom_name.is_some() {
        let _ = js_sys::Reflect::set(&made, &JsValue::from_str(\"name\"), &__js::str_to_js(&error.name()));
    }
    made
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
