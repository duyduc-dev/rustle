//! A quick hash for the keys of maps and sets.
//!
//! Rust's own is made to withstand keys chosen to collide, which costs time. In
//! Wasm it has no random numbers to start from, so it offers little of that here.

use std::hash::{BuildHasherDefault, Hasher};

/// For `HashMap<K, V, QuickHash>`.
pub(crate) type QuickHash = BuildHasherDefault<QuickHasher>;

/// An odd number with its bits well spread.
const SPREAD: u64 = 0x517c_c1b7_2722_0a95;

#[derive(Default)]
pub(crate) struct QuickHasher(u64);

impl QuickHasher {
    fn add(&mut self, word: u64) {
        self.0 = (self.0.rotate_left(5) ^ word).wrapping_mul(SPREAD);
    }
}

impl Hasher for QuickHasher {
    fn write(&mut self, bytes: &[u8]) {
        let (words, rest) = bytes.as_chunks::<8>();
        for word in words {
            self.add(u64::from_le_bytes(*word));
        }
        if !rest.is_empty() {
            // Put together byte by byte: copying so few into an array takes a
            // call to `memcpy`, which costs more.
            let last = rest.iter().rev();
            self.add(last.fold(0, |word, &byte| word << 8 | u64::from(byte)));
        }
    }

    fn write_u8(&mut self, value: u8) {
        self.add(value.into());
    }

    fn write_u32(&mut self, value: u32) {
        self.add(value.into());
    }

    fn write_u64(&mut self, value: u64) {
        self.add(value);
    }

    fn write_usize(&mut self, value: usize) {
        self.add(value as u64);
    }

    fn write_i32(&mut self, value: i32) {
        self.add(value as u64);
    }

    // The table picks a place from the low bits, which so far depend only on the
    // low bits of what was added: whole `number`s have all zeros there. This
    // mixes the high bits into them.
    fn finish(&self) -> u64 {
        let mixed = (self.0 ^ (self.0 >> 32)).wrapping_mul(SPREAD);
        mixed ^ (mixed >> 32)
    }
}
