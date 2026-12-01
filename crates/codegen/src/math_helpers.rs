//! Rust text of the helpers behind `Math`, where Rust's own functions behave
//! differently from JavaScript's.

/// `Math.min`
pub(crate) const MIN: &str = "
/// `Math.min`: `NaN` if either is, and `-0` is below `0`.
fn __min(a: f64, b: f64) -> f64 {
    if a < b || a.is_nan() || (a == b && a.is_sign_negative()) {
        a
    } else {
        b
    }
}
";

/// `Math.max`
pub(crate) const MAX: &str = "
/// `Math.max`: `NaN` if either is, and `0` is above `-0`.
fn __max(a: f64, b: f64) -> f64 {
    if a > b || a.is_nan() || (a == b && b.is_sign_negative()) {
        a
    } else {
        b
    }
}
";

/// `Math.round`
pub(crate) const ROUND: &str = "
/// `Math.round`: halves go up, so `-2.5` gives `-2`. Rust's `round` gives `-3`.
fn __round(x: f64) -> f64 {
    let up = x.ceil();
    if up - 0.5 > x { up - 1.0 } else { up }
}
";

/// `performance.now`
pub(crate) const PERFORMANCE_NOW: &str = "
// `performance.now()` of the browser, or of Node.
#[wasm_bindgen::prelude::wasm_bindgen]
extern \"C\" {
    #[wasm_bindgen::prelude::wasm_bindgen(js_namespace = performance, js_name = now)]
    fn __performance_now() -> f64;
}
";

/// `Math.sign`
pub(crate) const SIGN: &str = "
/// `Math.sign`: `0`, `-0` and `NaN` are returned as they are.
fn __sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}
";

/// `x ** 2`
pub(crate) const SQUARE: &str = "
/// `x ** 2`: one multiplication gives exactly what JavaScript's power does.
fn __square(x: f64) -> f64 {
    x * x
}
";

/// `x ** 0.5`
pub(crate) const HALF_POWER: &str = "
/// `x ** 0.5`: a square root, which Wasm computes itself. For zero and below the
/// two differ, so JavaScript is asked.
fn __half_power(x: f64) -> f64 {
    if x > 0.0 {
        x.sqrt()
    } else {
        js_sys::Math::pow(x, 0.5)
    }
}
";

/// `Number.isInteger`
pub(crate) const IS_INTEGER: &str = "
/// `Number.isInteger`. The fraction of an infinity or `NaN` is `NaN`.
fn __is_integer(x: f64) -> bool {
    x.fract() == 0.0
}
";

/// `Number.isSafeInteger`
pub(crate) const IS_SAFE_INTEGER: &str = "
/// `Number.isSafeInteger`
fn __is_safe_integer(x: f64) -> bool {
    __is_integer(x) && x.abs() <= 9007199254740991.0
}
";

/// A `number` for a bitwise operator.
pub(crate) const INT32: &str = "
/// The 32 bits JS takes from a number: the fraction is dropped and the rest
/// wraps around. `NaN` and infinities give 0.
fn __int32(x: f64) -> i32 {
    if x.is_finite() {
        x.trunc().rem_euclid(4294967296.0) as u32 as i32
    } else {
        0
    }
}
";

pub(crate) const SHIFT_LEFT: &str = "
/// `a << by`: only the last five bits of `by` count.
fn __shl(a: i32, by: i32) -> i32 {
    a.wrapping_shl(by as u32)
}
";

pub(crate) const SHIFT_RIGHT: &str = "
/// `a >> by`, which keeps the sign.
fn __shr(a: i32, by: i32) -> i32 {
    a.wrapping_shr(by as u32)
}
";

pub(crate) const SHIFT_RIGHT_UNSIGNED: &str = "
/// `a >>> by`: the bits are read as unsigned, so the result can exceed an `i32`.
fn __ushr(a: i32, by: i32) -> f64 {
    f64::from((a as u32).wrapping_shr(by as u32))
}
";
