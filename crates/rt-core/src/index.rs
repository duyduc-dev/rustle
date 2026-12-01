//! Array and string indexes.

/// A value that can index a string or an array.
// A trait lists what several types can do, like an `interface` in TS. Unlike TS,
// each type states how it does it, in an `impl` block.
pub trait Index {
    /// The position it names in something of this length. Stops the program if it
    /// names none.
    fn position(self, length: usize) -> usize;
}

impl Index for f64 {
    #[track_caller]
    fn position(self, length: usize) -> usize {
        if self.fract() == 0.0 && self >= 0.0 && self < length as f64 {
            self as usize
        } else {
            out_of_range(self, length)
        }
    }
}

impl Index for i32 {
    #[inline]
    #[track_caller]
    fn position(self, length: usize) -> usize {
        // As an unsigned number a negative index is huge, so one comparison
        // checks both ends, without any float arithmetic.
        if (self as u32 as usize) < length {
            self as usize
        } else {
            out_of_range(f64::from(self), length)
        }
    }
}

/// Loop counters that tsrs keeps as integers.
impl Index for i64 {
    #[inline]
    #[track_caller]
    fn position(self, length: usize) -> usize {
        if (self as u64) < length as u64 {
            self as usize
        } else {
            out_of_range(self as f64, length)
        }
    }
}

/// Where an argument of `slice`, or a position to search from, points in
/// something of this length, by the rules of JS: fractions are dropped, negative
/// values count from the end, and the result is kept within the bounds.
pub(crate) fn relative_bound(value: f64, length: usize) -> usize {
    let length = length as f64;
    let whole = if value.is_nan() { 0.0 } else { value.trunc() };
    let from_start = if whole < 0.0 { length + whole } else { whole };
    from_start.clamp(0.0, length) as usize
}

/// The position `at(value)` names in something of this length, if any: fractions
/// are dropped and negative values count from the end.
pub(crate) fn position_from_end(value: f64, length: usize) -> Option<usize> {
    let whole = if value.is_nan() { 0.0 } else { value.trunc() };
    let position = if whole < 0.0 {
        length as f64 + whole
    } else {
        whole
    };
    (position >= 0.0 && position < length as f64).then_some(position as usize)
}

// The return type `!` means this function never returns.
#[track_caller]
pub(crate) fn out_of_range(index: f64, length: usize) -> ! {
    panic!("index {index} is out of range for length {length}");
}
