//! Galloping search of V8's TimSort: where an item goes in a sorted run.

use super::timsort::{Order, Sorter};

/// Where `key` goes in the sorted `array[base..base + length]`, before the items
/// equal to it. `hint` is where to start looking.
pub(super) fn gallop_left<T: Clone, F: Fn(&T, &T) -> Order>(
    sorter: &Sorter<T, F>,
    array: &[T],
    key: &T,
    base: isize,
    length: isize,
    hint: isize,
) -> isize {
    let item = |i: isize| &array[(base + i) as usize];
    let (mut last, mut offset) = (0isize, 1isize);
    if sorter.order(item(hint), key) < 0.0 {
        // Gallop right until `a[hint + last] < key <= a[hint + offset]`.
        let max = length - hint;
        while offset < max {
            if sorter.order(item(hint + offset), key) >= 0.0 {
                break;
            }
            last = offset;
            offset = (offset << 1) + 1;
        }
        offset = offset.min(max);
        last += hint;
        offset += hint;
    } else {
        // Gallop left until `a[hint - offset] < key <= a[hint - last]`.
        let max = hint + 1;
        while offset < max {
            if sorter.order(item(hint - offset), key) < 0.0 {
                break;
            }
            last = offset;
            offset = (offset << 1) + 1;
        }
        offset = offset.min(max);
        let previous = last;
        last = hint - offset;
        offset = hint - previous;
    }
    // Now `a[last] < key <= a[offset]`: a binary search finds the place.
    last += 1;
    while last < offset {
        let m = last + ((offset - last) >> 1);
        if sorter.order(item(m), key) < 0.0 {
            last = m + 1;
        } else {
            offset = m;
        }
    }
    offset
}

/// Like `gallop_left`, but after the items equal to `key`.
pub(super) fn gallop_right<T: Clone, F: Fn(&T, &T) -> Order>(
    sorter: &Sorter<T, F>,
    array: &[T],
    key: &T,
    base: isize,
    length: isize,
    hint: isize,
) -> isize {
    let item = |i: isize| &array[(base + i) as usize];
    let (mut last, mut offset) = (0isize, 1isize);
    if sorter.order(key, item(hint)) < 0.0 {
        // Gallop left until `a[hint - offset] <= key < a[hint - last]`.
        let max = hint + 1;
        while offset < max {
            if sorter.order(key, item(hint - offset)) >= 0.0 {
                break;
            }
            last = offset;
            offset = (offset << 1) + 1;
        }
        offset = offset.min(max);
        let previous = last;
        last = hint - offset;
        offset = hint - previous;
    } else {
        // Gallop right until `a[hint + last] <= key < a[hint + offset]`.
        let max = length - hint;
        while offset < max {
            if sorter.order(key, item(hint + offset)) < 0.0 {
                break;
            }
            last = offset;
            offset = (offset << 1) + 1;
        }
        offset = offset.min(max);
        last += hint;
        offset += hint;
    }
    last += 1;
    while last < offset {
        let m = last + ((offset - last) >> 1);
        if sorter.order(key, item(m)) < 0.0 {
            offset = m;
        } else {
            last = m + 1;
        }
    }
    offset
}
