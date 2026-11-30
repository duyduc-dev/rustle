//! What can be a key of a `Map` or a member of a `Set`.

use super::Str;
use std::hash::Hash;
use std::rc::Rc;

/// A value that can be looked up. Two keys are the same where JS finds them so:
/// `NaN` is itself, `-0` is `0`, and objects are the very same object.
// `type Hashed` is a type each implementation chooses, to look the key up by.
pub trait Key: Clone + 'static {
    type Hashed: Eq + Hash;

    fn hashed(&self) -> Self::Hashed;

    /// The key as it is kept: JS keeps `-0` as `0`.
    fn stored(self) -> Self {
        self
    }
}

impl Key for f64 {
    type Hashed = u64;

    fn hashed(&self) -> u64 {
        if self.is_nan() {
            // There are many `NaN`s. All are one key.
            f64::NAN.to_bits()
        } else {
            self.stored().to_bits()
        }
    }

    fn stored(self) -> f64 {
        if self == 0.0 { 0.0 } else { self }
    }
}

impl Key for i32 {
    type Hashed = i32;

    fn hashed(&self) -> i32 {
        *self
    }
}

impl Key for bool {
    type Hashed = bool;

    fn hashed(&self) -> bool {
        *self
    }
}

impl Key for Str {
    type Hashed = Str;

    fn hashed(&self) -> Str {
        self.clone()
    }
}

/// Objects are looked up by where they are in memory. The map holds the object,
/// so nothing else can come to be at that place.
impl<T: 'static> Key for Rc<T> {
    type Hashed = usize;

    fn hashed(&self) -> usize {
        Rc::as_ptr(self) as usize
    }
}
