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
