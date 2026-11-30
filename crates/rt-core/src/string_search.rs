//! Finding text: `indexOf`, `includes`, `startsWith` and `endsWith`.

use super::Str;

impl Str {
    /// `s.indexOf(search)`
    pub fn index_of(&self, search: &Str) -> i32 {
        self.index_of_from(search, 0)
    }

    /// `s.indexOf(search, from)`
    pub fn index_of_from(&self, search: &Str, from: impl Into<f64>) -> i32 {
        let from = self.position(from.into());
        // A string is far shorter than the largest `i32`.
        self.find(search, from).map_or(-1, |at| at as i32)
    }

    /// `s.lastIndexOf(search)`
    pub fn last_index_of(&self, search: &Str) -> i32 {
        self.last_index_of_from(search, f64::INFINITY)
    }

    /// `s.lastIndexOf(search, from)`: the last match that starts at or before
    /// `from`.
    pub fn last_index_of_from(&self, search: &Str, from: impl Into<f64>) -> i32 {
        let from = from.into();
        // Unlike elsewhere, `NaN` means "from the end".
        let from = if from.is_nan() { f64::INFINITY } else { from };
        let (units, search) = (self.units(), search.units());
        let Some(last) = units.len().checked_sub(search.len()) else {
            return -1;
        };
        let start = self.position(from).min(last);
        let found = (0..=start)
            .rev()
            .find(|&at| units[at..].starts_with(search));
        found.map_or(-1, |at| at as i32)
    }

    /// `s.includes(search)`
    pub fn includes(&self, search: &Str) -> bool {
        self.index_of(search) >= 0
    }

    /// `s.includes(search, from)`
    pub fn includes_from(&self, search: &Str, from: impl Into<f64>) -> bool {
        self.index_of_from(search, from) >= 0
    }

    /// `s.startsWith(search)`
    pub fn starts_with(&self, search: &Str) -> bool {
        self.units().starts_with(search.units())
    }

    /// `s.startsWith(search, position)`
    pub fn starts_with_at(&self, search: &Str, position: impl Into<f64>) -> bool {
        let start = self.position(position.into());
        self.units()[start..].starts_with(search.units())
    }

    /// `s.endsWith(search)`
    pub fn ends_with(&self, search: &Str) -> bool {
        self.units().ends_with(search.units())
    }

    /// `s.endsWith(search, end)`: does the part before `end` end so?
    pub fn ends_with_at(&self, search: &Str, end: impl Into<f64>) -> bool {
        let end = self.position(end.into());
        self.units()[..end].ends_with(search.units())
    }

    /// Where `search` first appears at or after `from`, which is in the string.
    pub(crate) fn find(&self, search: &Str, from: usize) -> Option<usize> {
        let (units, search) = (self.units(), search.units());
        let Some(&first) = search.first() else {
            return Some(from);
        };
        // The places where a match could start.
        let last = units.len().checked_sub(search.len())?;
        let mut starts = units.get(from..=last)?;
        let mut at = from;
        // Skip from one place with the first unit to the next.
        while let Some(skipped) = starts.iter().position(|&unit| unit == first) {
            at += skipped;
            if units[at..].starts_with(search) {
                return Some(at);
            }
            at += 1;
            starts = &starts[skipped + 1..];
        }
        None
    }

    /// A position given to a search, by the rules of JS: fractions are dropped
    /// and the result is kept within the string.
    fn position(&self, value: f64) -> usize {
        // `max` turns `NaN` into 0.
        value.max(0.0).min(self.units().len() as f64) as usize
    }
}
