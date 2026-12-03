//! `charAt`, `at` and `substring`.

use super::Str;

impl Str {
    /// `s.charAt(index)`: empty where there is no code unit.
    pub fn char_at(&self, index: impl Into<f64>) -> Str {
        let index = index.into();
        // A fraction is dropped and `NaN` counts as 0.
        let at = if index.is_nan() { 0.0 } else { index.trunc() };
        let unit = (at >= 0.0).then(|| self.units().get(at as usize));
        match unit.flatten() {
            Some(&unit) => Str::one(unit),
            None => Str::new(""),
        }
    }

    /// `s.at(index)`, where a negative index counts from the end. `None` stands
    /// for the `undefined` of JS.
    pub fn at(&self, index: impl Into<f64>) -> Option<Str> {
        let position = super::position_from_end(index.into(), self.units().len())?;
        Some(Str::one(self.units()[position]))
    }

    /// `s.codePointAt(index)`: a pair of code units that make one character is
    /// read as that character. `None` stands for the `undefined` of JS.
    pub fn code_point_at(&self, index: impl Into<f64>) -> Option<f64> {
        let index = index.into();
        let at = if index.is_nan() { 0.0 } else { index.trunc() };
        if at < 0.0 {
            return None;
        }
        let units = self.units();
        let first = u32::from(*units.get(at as usize)?);
        if (0xD800..0xDC00).contains(&first)
            && let Some(&next) = units.get(at as usize + 1)
            && (0xDC00..0xE000).contains(&next)
        {
            let second = u32::from(next);
            return Some(f64::from(
                0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00),
            ));
        }
        Some(f64::from(first))
    }

    /// `s.substring(start, end)`: both are kept within the string, and the
    /// smaller one comes first.
    pub fn substring(&self, start: impl Into<f64>, end: impl Into<f64>) -> Str {
        let length = self.units().len() as f64;
        // `max` turns `NaN` into 0.
        let bound = |value: f64| value.trunc().max(0.0).min(length) as usize;
        let (a, b) = (bound(start.into()), bound(end.into()));
        self.part(a.min(b), a.max(b))
    }

    /// `s.substring(start)`
    pub fn substring_from(&self, start: impl Into<f64>) -> Str {
        self.substring(start, self.length())
    }
}
