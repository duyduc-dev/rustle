//! Reading parts of a string: `s[i]` and `slice`.

use super::Index;
use super::Str;

impl Str {
    /// `s[index]`. Stops where JS would give `undefined`.
    // `impl Index` accepts any type that implements `Index`: `i32` and `f64`.
    // `track_caller` makes a stop here report the line that called this method.
    #[track_caller]
    pub fn get(&self, index: impl Index) -> Str {
        let units = self.units();
        Str::one(units[index.position(units.len())])
    }

    /// `s.slice(start, end)`
    pub fn slice(&self, start: impl Into<f64>, end: impl Into<f64>) -> Str {
        let start = self.slice_bound(start.into());
        let end = self.slice_bound(end.into());
        match self.units().get(start..end) {
            Some([unit]) => Str::one(*unit),
            Some(units) => Str::from_units(units.to_vec()),
            // The end comes before the start.
            None => Str::from_units(Vec::new()),
        }
    }

    /// `s.slice(start)`
    pub fn slice_from(&self, start: impl Into<f64>) -> Str {
        self.slice(start, self.length())
    }

    /// Where a `slice` argument points, by the rules of JS: fractions are
    /// dropped, negative values count from the end, and the result is kept
    /// within the string.
    pub(crate) fn slice_bound(&self, value: f64) -> usize {
        let length = self.units().len() as f64;
        let whole = if value.is_nan() { 0.0 } else { value.trunc() };
        let from_start = if whole < 0.0 { length + whole } else { whole };
        from_start.clamp(0.0, length) as usize
    }
}
