//! `Str`, a string that behaves like a JavaScript string.

use std::rc::Rc;

/// A string that behaves like a JavaScript string.
///
/// It is stored as UTF-16, so `length` and indexing mean the same as in JS.
/// (Rust's own `String` is UTF-8.) Cloning is cheap: clones share the text
/// through an `Rc` until one of them is appended to.
// `derive` writes the copying code for us.
#[derive(Clone)]
pub struct Str {
    pub(crate) text: Text,
}

#[derive(Clone)]
pub(crate) enum Text {
    /// Exactly one code unit, kept in place. `s[i]` and literals such as `"a"`
    /// therefore need no memory allocation.
    One([u16; 1]),
    Shared(Rc<Vec<u16>>),
}

impl Str {
    pub fn new(text: &str) -> Str {
        let mut units = text.encode_utf16();
        if let (Some(unit), None) = (units.next(), units.next()) {
            return Str::one(unit);
        }
        // UTF-16 never needs more units than UTF-8 needs bytes.
        let mut units = Vec::with_capacity(text.len());
        units.extend(text.encode_utf16());
        Str::from_units(units)
    }

    /// From UTF-16 code units, which may include unpaired surrogates.
    pub fn from_units(units: Vec<u16>) -> Str {
        Str {
            text: Text::Shared(Rc::new(units)),
        }
    }

    /// From text known to be ASCII, such as a number, where every byte is one
    /// code unit.
    pub(crate) fn from_ascii(text: &str) -> Str {
        match text.as_bytes() {
            &[byte] => Str::one(u16::from(byte)),
            bytes => Str::from_units(bytes.iter().map(|&byte| u16::from(byte)).collect()),
        }
    }

    pub(crate) fn one(unit: u16) -> Str {
        Str {
            text: Text::One([unit]),
        }
    }

    pub fn units(&self) -> &[u16] {
        match &self.text {
            Text::One(unit) => unit,
            Text::Shared(units) => units,
        }
    }

    /// `s.length`
    pub fn length(&self) -> i32 {
        // JS engines cap strings well below this.
        i32::try_from(self.units().len()).expect("string is too long")
    }

    /// `a + b + ...`, with one allocation however many parts there are.
    pub fn concat(parts: &[&Str]) -> Str {
        let total = parts.iter().map(|part| part.units().len()).sum();
        let mut units = Vec::with_capacity(total);
        for part in parts {
            units.extend_from_slice(part.units());
        }
        Str::from_units(units)
    }

    /// `s += other`
    pub fn append(&mut self, other: Str) {
        match &mut self.text {
            // `make_mut` gives write access, copying the text first only if
            // another `Str` still shares it. Repeated appends therefore stay fast.
            Text::Shared(units) => Rc::make_mut(units).extend_from_slice(other.units()),
            Text::One(_) => *self = Str::concat(&[&*self, &other]),
        }
    }
}
