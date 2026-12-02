//! `Math.hypot`: not a library function in V8. It scales by the largest value
//! and adds the squares with Kahan's compensation.

/// `Math.hypot(a, b)`
pub fn hypot(a: f64, b: f64) -> f64 {
    let values = [a.abs(), b.abs()];
    // An infinity wins over a `NaN`.
    if values.contains(&f64::INFINITY) {
        return f64::INFINITY;
    }
    if values.iter().any(|v| v.is_nan()) {
        return f64::NAN;
    }
    let max = values[0].max(values[1]);
    if max == 0.0 {
        return 0.0;
    }
    let (mut sum, mut compensation) = (0.0f64, 0.0f64);
    for value in values {
        let n = value / max;
        let summand = n * n - compensation;
        let preliminary = sum + summand;
        compensation = (preliminary - sum) - summand;
        sum = preliminary;
    }
    sum.sqrt() * max
}
