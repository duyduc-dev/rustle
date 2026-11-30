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

// The return type `!` means this function never returns.
#[track_caller]
pub(crate) fn out_of_range(index: f64, length: usize) -> ! {
    panic!("index {index} is out of range for length {length}");
}
