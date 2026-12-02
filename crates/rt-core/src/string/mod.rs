//! `Str`, a string that behaves like a JavaScript string.

mod at;
mod case;
mod case_exceptions;
mod edit;
mod literal;
mod methods;
mod order;
mod search;
mod split;
mod traits;
mod which;
use super::*;
pub(crate) use split::before_space;

use std::rc::Rc;

/// A string that behaves like a JavaScript string.
///
/// It is stored as UTF-16, so `length` and indexing mean the same as in JS.
/// (Rust's own `String` is UTF-8.) A short text is kept in the value itself. A
/// longer one is shared through an `Rc` by its clones, until one of them is
/// appended to. Either way, cloning is cheap.
// `derive` writes the copying code for us.
#[derive(Clone)]
pub struct Str {
    text: Text,
}

/// How many code units a `Str` holds in itself. The code generator knows this
/// number too (`SHORT_TEXT`).
pub(crate) const SHORT: usize = 7;

#[derive(Clone)]
enum Text {
    /// Up to `SHORT` code units, kept in place, so that no memory is allocated.
    /// Only the first `length` of them count.
    Short {
        length: u8,
        units: [u16; SHORT],
    },
    Shared(Rc<Vec<u16>>),
}

impl Str {
    pub fn new(text: &str) -> Str {
        let mut short = [0; SHORT];
        let mut length = 0;
        for unit in text.encode_utf16() {
            if length == SHORT {
                return Str::long(text);
            }
            short[length] = unit;
            length += 1;
        }
        Str {
            text: Text::Short {
                length: length as u8,
                units: short,
            },
        }
    }

    fn long(text: &str) -> Str {
        // UTF-16 never needs more units than UTF-8 needs bytes.
        let mut units = Vec::with_capacity(text.len());
        units.extend(text.encode_utf16());
        Str::shared(units)
    }

    fn shared(units: Vec<u16>) -> Str {
        Str {
            text: Text::Shared(Rc::new(units)),
        }
    }

    /// From UTF-16 code units, which may include unpaired surrogates.
    pub fn from_units(units: Vec<u16>) -> Str {
        if units.len() <= SHORT {
            return Str::from_slice(&units);
        }
        Str::shared(units)
    }

    /// A copy of these code units.
    #[inline]
    pub(crate) fn from_slice(units: &[u16]) -> Str {
        if units.len() > SHORT {
            return Str::shared(units.to_vec());
        }
        let mut short = [0; SHORT];
        short[..units.len()].copy_from_slice(units);
        Str {
            text: Text::Short {
                length: units.len() as u8,
                units: short,
            },
        }
    }

    /// From text known to be ASCII, such as a number, where every byte is one
    /// code unit.
    pub(crate) fn from_ascii(text: &str) -> Str {
        if text.len() <= SHORT {
            return Str::ascii(text);
        }
        Str::shared(text.bytes().map(u16::from).collect())
    }

    /// A literal of at most `SHORT` ASCII characters.
    // A `const fn` can run while the program is compiled, as it does here for a
    // literal: the finished value is part of the Wasm.
    #[inline]
    pub const fn ascii(text: &str) -> Str {
        let bytes = text.as_bytes();
        let mut units = [0; SHORT];
        // A `const fn` cannot use `for`.
        let mut at = 0;
        while at < bytes.len() {
            units[at] = bytes[at] as u16;
            at += 1;
        }
        Str {
            text: Text::Short {
                length: at as u8,
                units,
            },
        }
    }

    #[inline]
    pub(crate) fn one(unit: u16) -> Str {
        Str::from_slice(&[unit])
    }

    #[inline]
    pub fn units(&self) -> &[u16] {
        match &self.text {
            Text::Short { length, units } => &units[..usize::from(*length)],
            Text::Shared(units) => units,
        }
    }

    /// `s.length`
    pub fn length(&self) -> i32 {
        // JS engines cap strings well below this.
        i32::try_from(self.units().len()).expect("string is too long")
    }

    /// `a + b + ...`, with one allocation at most, however many parts there are.
    pub fn concat(parts: &[&Str]) -> Str {
        let total = parts.iter().map(|part| part.units().len()).sum();
        if total <= SHORT {
            let mut short = [0; SHORT];
            let mut end = 0;
            for part in parts {
                let units = part.units();
                short[end..end + units.len()].copy_from_slice(units);
                end += units.len();
            }
            return Str::from_slice(&short[..end]);
        }
        let mut units = Vec::with_capacity(total);
        for part in parts {
            units.extend_from_slice(part.units());
        }
        Str::shared(units)
    }

    /// `s += other`
    pub fn append(&mut self, other: Str) {
        let added = other.units();
        match &mut self.text {
            // `make_mut` gives write access, copying the text first only if
            // another `Str` still shares it. Repeated appends therefore stay fast.
            Text::Shared(units) => Rc::make_mut(units).extend_from_slice(added),
            Text::Short { length, units } => {
                let start = usize::from(*length);
                let end = start + added.len();
                if end <= SHORT {
                    units[start..end].copy_from_slice(added);
                    *length = end as u8;
                } else {
                    // Room to spare, since more is likely to follow.
                    let mut grown = Vec::with_capacity(end.max(4 * SHORT));
                    grown.extend_from_slice(&units[..start]);
                    grown.extend_from_slice(added);
                    *self = Str::shared(grown);
                }
            }
        }
    }
}
