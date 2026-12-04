//! Reading parts of a string: `s[i]`, `charCodeAt` and `slice`.

use super::Index;
use super::Str;
use super::relative_bound;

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
        let length = self.units().len();
        let start = relative_bound(start.into(), length);
        let end = relative_bound(end.into(), length);
        match self.units().get(start..end) {
            Some(units) => Str::from_slice(units),
            // The end comes before the start.
            None => Str::from_units(Vec::new()),
        }
    }

    /// `s.substr(start, length)`: the start counts from the end if negative.
    pub fn substr(&self, start: impl Into<f64>, length: impl Into<f64>) -> Str {
        let size = self.units().len();
        let start = relative_bound(start.into(), size);
        let length = length.into();
        let whole = if length.is_nan() { 0.0 } else { length.trunc() };
        let end = (start as f64 + whole.max(0.0)).min(size as f64) as usize;
        Str::from_slice(&self.units()[start..end])
    }

    /// `s.substr(start)`
    pub fn substr_from(&self, start: impl Into<f64>) -> Str {
        self.substr(start, self.length())
    }

    /// `s.charCodeAt(index)`: `NaN` where there is no code unit, as in JS.
    pub fn char_code_at(&self, index: impl Into<f64>) -> f64 {
        let index = index.into();
        // A fraction is dropped and `NaN` counts as 0.
        let at = if index.is_nan() { 0.0 } else { index.trunc() };
        if at < 0.0 {
            return f64::NAN;
        }
        let unit = self.units().get(at as usize);
        unit.map_or(f64::NAN, |&unit| f64::from(unit))
    }

    /// `String.fromCharCode(a, b)`: each number becomes a code unit, modulo 65536.
    pub fn from_char_codes(codes: &[f64]) -> Str {
        let units = codes
            .iter()
            .map(|&code| {
                // `NaN` and the infinities count as 0.
                let whole = if code.is_finite() { code.trunc() } else { 0.0 };
                whole.rem_euclid(65536.0) as u16
            })
            .collect();
        Str::from_units(units)
    }

    /// `s.slice(start)`
    pub fn slice_from(&self, start: impl Into<f64>) -> Str {
        self.slice(start, self.length())
    }
}
