//! Which of a few texts a string is.

use super::Str;

impl Str {
    /// The position of this string among `texts`, or their count if it is none
    /// of them. For `switch`.
    pub fn which(&self, texts: &[&str]) -> usize {
        // `encode_utf16` gives the code units of a Rust string one at a time, so
        // nothing is allocated. `position` is like `findIndex`.
        let same = |text: &&str| text.encode_utf16().eq(self.units().iter().copied());
        texts.iter().position(same).unwrap_or(texts.len())
    }
}
