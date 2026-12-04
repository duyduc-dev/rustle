//! Taking a string apart: `split`, `trim` and its characters.

use super::Array;
use super::Str;

impl Str {
    /// `s.split(separator, limit)`
    pub fn split_limit(&self, separator: &Str, limit: impl Into<f64>) -> Array<Str> {
        // As JS: the limit is a `uint32`, so a negative one wraps around.
        let limit = limit.into();
        let limit = if limit.is_finite() {
            limit.trunc().rem_euclid(4_294_967_296.0) as usize
        } else {
            0
        };
        let parts = self.split(separator);
        if limit < parts.length() as usize {
            Array::from_vec((0..limit).map(|i| parts.get(i as i32)).collect())
        } else {
            parts
        }
    }

    /// `s.split(separator)`
    pub fn split(&self, separator: &Str) -> Array<Str> {
        // An empty separator gives every code unit by itself.
        if separator.units().is_empty() {
            let units = self.units().iter();
            return Array::from_vec(units.map(|&unit| Str::one(unit)).collect());
        }
        let mut parts = Vec::new();
        let mut start = 0;
        while let Some(at) = self.find(separator, start) {
            parts.push(self.part(start, at));
            start = at + separator.units().len();
        }
        parts.push(self.part(start, self.units().len()));
        Array::from_vec(parts)
    }

    /// `s.trim()`
    pub fn trim(&self) -> Str {
        self.trim_start().trim_end()
    }

    /// `s.trimStart()`
    pub fn trim_start(&self) -> Str {
        let units = self.units();
        self.part(units.len() - self.after_space().len(), units.len())
    }

    /// The units after any white space at the start, without copying them.
    pub(crate) fn after_space(&self) -> &[u16] {
        let units = self.units();
        let start = units.iter().position(|&unit| !is_space(unit));
        &units[start.unwrap_or(units.len())..]
    }

    /// `s.trimEnd()`
    pub fn trim_end(&self) -> Str {
        self.part(0, before_space(self.units()).len())
    }

    /// The characters, as `for (const c of s)` finds them: a pair of surrogates
    /// is one, and a surrogate alone is one too.
    pub fn characters(&self) -> Array<Str> {
        let units = self.units();
        let mut found = Vec::new();
        let mut start = 0;
        while start < units.len() {
            let paired = matches!(units[start], 0xd800..=0xdbff)
                && matches!(units.get(start + 1), Some(0xdc00..=0xdfff));
            let end = start + if paired { 2 } else { 1 };
            found.push(self.part(start, end));
            start = end;
        }
        Array::from_vec(found)
    }

    /// The units from `start` up to `end`, both within the string.
    pub(crate) fn part(&self, start: usize, end: usize) -> Str {
        Str::from_slice(&self.units()[start..end])
    }
}

/// The units before any white space at the end.
pub(crate) fn before_space(units: &[u16]) -> &[u16] {
    let last = units.iter().rposition(|&unit| !is_space(unit));
    &units[..last.map_or(0, |at| at + 1)]
}

/// What JS counts as white space or the end of a line. Rust's own list differs.
fn is_space(unit: u16) -> bool {
    matches!(
        unit,
        0x09..=0x0D
            | 0x20
            | 0xA0
            | 0x1680
            | 0x2000..=0x200A
            | 0x2028
            | 0x2029
            | 0x202F
            | 0x205F
            | 0x3000
            | 0xFEFF
    )
}
