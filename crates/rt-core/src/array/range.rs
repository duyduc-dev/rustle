//! `Array.from({ length: n }, ...)`: the list of numbers it counts through.

use super::Array;

impl Array<i32> {
    /// `0, 1, ... n - 1`. JS throws a `RangeError` for a length that is not a
    /// whole number from 0 up, so this stops.
    #[track_caller]
    pub fn range(length: f64) -> Array<i32> {
        assert!(
            length >= 0.0 && length.fract() == 0.0 && length <= f64::from(i32::MAX),
            "Array.from: invalid array length"
        );
        Array::from_vec((0..length as i32).collect())
    }
}

impl<T: Clone> Array<T> {
    /// `new Array(n).fill(value)`. Stops for a length JS refuses.
    #[track_caller]
    pub fn filled(length: f64, value: T) -> Array<T> {
        assert!(
            length >= 0.0 && length.fract() == 0.0 && length <= f64::from(i32::MAX),
            "new Array: invalid array length"
        );
        Array::from_vec(vec![value; length as usize])
    }
}
