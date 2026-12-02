//! V8's TimSort: merging when the first run is the shorter. It is copied aside, and
//! the items go back in order from the front, galloping when one run keeps winning.

use super::timsort::{MIN_GALLOP, Order, Sorter};
use super::timsort_gallop::{gallop_left, gallop_right};

impl<T: Clone, F: Fn(&T, &T) -> Order> Sorter<T, F> {
    pub(super) fn merge_low(
        &mut self,
        base_a: isize,
        length_a_arg: isize,
        base_b: isize,
        length_b_arg: isize,
    ) {
        let (mut length_a, mut length_b) = (length_a_arg, length_b_arg);
        let temp: Vec<T> = self.work[base_a as usize..(base_a + length_a) as usize].to_vec();
        let (mut dest, mut cursor_temp, mut cursor_b) = (base_a, 0isize, base_b);
        self.work[dest as usize] = self.at(cursor_b).clone();
        dest += 1;
        cursor_b += 1;
        // `true` is the label `Succeed`, `false` is `CopyB`.
        let succeed = 'merge: {
            length_b -= 1;
            if length_b == 0 {
                break 'merge true;
            }
            if length_a == 1 {
                break 'merge false;
            }
            let mut min_gallop = self.min_gallop;
            loop {
                let (mut wins_a, mut wins_b) = (0isize, 0isize);
                loop {
                    let order = self.order(self.at(cursor_b), &temp[cursor_temp as usize]);
                    if order < 0.0 {
                        self.work[dest as usize] = self.at(cursor_b).clone();
                        dest += 1;
                        cursor_b += 1;
                        wins_b += 1;
                        length_b -= 1;
                        wins_a = 0;
                        if length_b == 0 {
                            break 'merge true;
                        }
                        if wins_b >= min_gallop {
                            break;
                        }
                    } else {
                        self.work[dest as usize] = temp[cursor_temp as usize].clone();
                        dest += 1;
                        cursor_temp += 1;
                        wins_a += 1;
                        length_a -= 1;
                        wins_b = 0;
                        if length_a == 1 {
                            break 'merge false;
                        }
                        if wins_a >= min_gallop {
                            break;
                        }
                    }
                }
                min_gallop += 1;
                let mut first = true;
                while wins_a >= MIN_GALLOP || wins_b >= MIN_GALLOP || first {
                    first = false;
                    min_gallop = (min_gallop - 1).max(1);
                    self.min_gallop = min_gallop;
                    let key = self.at(cursor_b).clone();
                    wins_a = gallop_right(self, &temp, &key, cursor_temp, length_a, 0);
                    if wins_a > 0 {
                        Self::copy(&temp, cursor_temp, &mut self.work, dest, wins_a);
                        dest += wins_a;
                        cursor_temp += wins_a;
                        length_a -= wins_a;
                        if length_a == 1 {
                            break 'merge false;
                        }
                        // Impossible with a consistent comparison.
                        if length_a == 0 {
                            break 'merge true;
                        }
                    }
                    self.work[dest as usize] = self.at(cursor_b).clone();
                    dest += 1;
                    cursor_b += 1;
                    length_b -= 1;
                    if length_b == 0 {
                        break 'merge true;
                    }
                    let key = temp[cursor_temp as usize].clone();
                    wins_b = gallop_left(self, &self.work, &key, cursor_b, length_b, 0);
                    if wins_b > 0 {
                        self.shift(cursor_b, dest, wins_b);
                        dest += wins_b;
                        cursor_b += wins_b;
                        length_b -= wins_b;
                        if length_b == 0 {
                            break 'merge true;
                        }
                    }
                    self.work[dest as usize] = temp[cursor_temp as usize].clone();
                    dest += 1;
                    cursor_temp += 1;
                    length_a -= 1;
                    if length_a == 1 {
                        break 'merge false;
                    }
                }
                min_gallop += 1;
                self.min_gallop = min_gallop;
            }
        };
        if succeed {
            if length_a > 0 {
                Self::copy(&temp, cursor_temp, &mut self.work, dest, length_a);
            }
        } else {
            // The last item of a goes at the end.
            self.shift(cursor_b, dest, length_b);
            self.work[(dest + length_b) as usize] = temp[cursor_temp as usize].clone();
        }
    }
}
