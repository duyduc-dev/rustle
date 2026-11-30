//! `join`.

use super::Array;
use super::Str;

/// A value that `join` can write.
pub trait Joined {
    /// Adds the value's text to the end of `units`.
    fn join_to(&self, units: &mut Vec<u16>);
}

impl Joined for Str {
    fn join_to(&self, units: &mut Vec<u16>) {
        units.extend_from_slice(self.units());
    }
}

impl Joined for f64 {
    fn join_to(&self, units: &mut Vec<u16>) {
        // Formats into a buffer on the stack, without making a `Str` first.
        let mut buffer = ryu_js::Buffer::new();
        units.extend(buffer.format(*self).bytes().map(u16::from));
    }
}

impl Joined for i32 {
    fn join_to(&self, units: &mut Vec<u16>) {
        f64::from(*self).join_to(units);
    }
}

impl Joined for bool {
    fn join_to(&self, units: &mut Vec<u16>) {
        Str::from(*self).join_to(units);
    }
}

/// As in JS, `null` adds nothing.
impl<T: Joined> Joined for Option<T> {
    fn join_to(&self, units: &mut Vec<u16>) {
        if let Some(value) = self {
            value.join_to(units);
        }
    }
}

impl<T: Clone + Joined> Array<T> {
    /// `a.join(separator)`
    pub fn join(&self, separator: &Str) -> Str {
        let mut units = Vec::new();
        // `enumerate` gives each item together with its position.
        for (index, item) in self.items.borrow().iter().enumerate() {
            if index > 0 {
                units.extend_from_slice(separator.units());
            }
            item.join_to(&mut units);
        }
        Str::from_units(units)
    }
}
