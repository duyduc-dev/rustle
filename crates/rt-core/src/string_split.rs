//! Taking a string apart: `split` and `trim`.

use super::Array;
use super::Str;

impl Str {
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
        let start = units.iter().position(|&unit| !is_space(unit));
        self.part(start.unwrap_or(units.len()), units.len())
    }

    /// `s.trimEnd()`
    pub fn trim_end(&self) -> Str {
        let last = self.units().iter().rposition(|&unit| !is_space(unit));
        self.part(0, last.map_or(0, |at| at + 1))
    }

    /// The units from `start` up to `end`, both within the string.
    pub(crate) fn part(&self, start: usize, end: usize) -> Str {
        match &self.units()[start..end] {
            [unit] => Str::one(*unit),
            units => Str::from_units(units.to_vec()),
        }
    }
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
