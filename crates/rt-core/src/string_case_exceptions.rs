//! The letters whose case V8 does not change, but Rust's newer Unicode data does.
//!
//! Found by changing the case of every code point in Node 24 and in the Wasm,
//! and checked in Chrome 158, which agrees with Node on all of them
//! (`tools/fuzz/check_unicode.mjs`). Pairs such as `U+A7DD` and `U+0277` were
//! added to Unicode after the data these engines have, and `U+1DF95` would turn
//! into `SS`. Check again when Node, Chrome or Rust is upgraded.

/// Sorted, for a binary search.
const UNCHANGED: &[char] = &[
    '\u{277}',
    '\u{27C}',
    '\u{A7DD}',
    '\u{A7E2}',
    '\u{AB4B}',
    '\u{AB4C}',
    '\u{AB6C}',
    '\u{AB6D}',
    '\u{1DF40}',
    '\u{1DF41}',
    '\u{1DF48}',
    '\u{1DF49}',
    '\u{1DF4A}',
    '\u{1DF4B}',
    '\u{1DF4D}',
    '\u{1DF4E}',
    '\u{1DF51}',
    '\u{1DF52}',
    '\u{1DF68}',
    '\u{1DF69}',
    '\u{1DF6A}',
    '\u{1DF6B}',
    '\u{1DF6C}',
    '\u{1DF6D}',
    '\u{1DF6E}',
    '\u{1DF6F}',
    '\u{1DF72}',
    '\u{1DF73}',
    '\u{1DF74}',
    '\u{1DF75}',
    '\u{1DF76}',
    '\u{1DF77}',
    '\u{1DF78}',
    '\u{1DF79}',
    '\u{1DF7A}',
    '\u{1DF7B}',
    '\u{1DF7C}',
    '\u{1DF7D}',
    '\u{1DF7E}',
    '\u{1DF7F}',
    '\u{1DF95}',
];

/// Is this a letter that V8 leaves as it is?
pub(super) fn is_unchanged(letter: char) -> bool {
    UNCHANGED.binary_search(&letter).is_ok()
}
