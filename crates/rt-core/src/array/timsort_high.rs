//! V8's TimSort: merging when the second run is the shorter. It is copied aside, and
//! the items go back in order from the back, galloping when one run keeps winning.

use super::timsort::{MIN_GALLOP, Order, Sorter};
use super::timsort_gallop::{gallop_left, gallop_right};

impl<T: Clone, F: Fn(&T, &T) -> Order> Sorter<T, F> {
    pub(super) fn merge_high(
        &mut self,
        base_a: isize,
        length_a_arg: isize,
        base_b: isize,
        length_b_arg: isize,
    ) {
        let (mut length_a, mut length_b) = (length_a_arg, length_b_arg);
        let temp: Vec<T> = self.work[base_b as usize..(base_b + length_b) as usize].to_vec();
        let mut dest = base_b + length_b - 1;
        let mut cursor_temp = length_b - 1;
        let mut cursor_a = base_a + length_a - 1;
        self.work[dest as usize] = self.at(cursor_a).clone();
        dest -= 1;
        cursor_a -= 1;
        // `true` is the label `Succeed`, `false` is `CopyA`.
        let succeed = 'merge: {
            length_a -= 1;
            if length_a == 0 {
                break 'merge true;
            }
            if length_b == 1 {
                break 'merge false;
            }
            let mut min_gallop = self.min_gallop;
            loop {
                let (mut wins_a, mut wins_b) = (0isize, 0isize);
                loop {
                    let order = self.order(&temp[cursor_temp as usize], self.at(cursor_a));
                    if order < 0.0 {
                        self.work[dest as usize] = self.at(cursor_a).clone();
                        dest -= 1;
                        cursor_a -= 1;
                        wins_a += 1;
                        length_a -= 1;
                        wins_b = 0;
                        if length_a == 0 {
                            break 'merge true;
                        }
                        if wins_a >= min_gallop {
                            break;
                        }
                    } else {
                        self.work[dest as usize] = temp[cursor_temp as usize].clone();
                        dest -= 1;
                        cursor_temp -= 1;
                        wins_b += 1;
                        length_b -= 1;
                        wins_a = 0;
                        if length_b == 1 {
                            break 'merge false;
                        }
                        if wins_b >= min_gallop {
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
                    let key = temp[cursor_temp as usize].clone();
                    let k = gallop_right(self, &self.work, &key, base_a, length_a, length_a - 1);
                    wins_a = length_a - k;
                    if wins_a > 0 {
                        dest -= wins_a;
                        cursor_a -= wins_a;
                        self.shift(cursor_a + 1, dest + 1, wins_a);
                        length_a -= wins_a;
                        if length_a == 0 {
                            break 'merge true;
                        }
                    }
                    self.work[dest as usize] = temp[cursor_temp as usize].clone();
                    dest -= 1;
                    cursor_temp -= 1;
                    length_b -= 1;
                    if length_b == 1 {
                        break 'merge false;
                    }
                    let key = self.at(cursor_a).clone();
                    let k = gallop_left(self, &temp, &key, 0, length_b, length_b - 1);
                    wins_b = length_b - k;
                    if wins_b > 0 {
                        dest -= wins_b;
                        cursor_temp -= wins_b;
                        Self::copy(&temp, cursor_temp + 1, &mut self.work, dest + 1, wins_b);
                        length_b -= wins_b;
                        if length_b == 1 {
                            break 'merge false;
                        }
                        // Impossible with a consistent comparison.
                        if length_b == 0 {
                            break 'merge true;
                        }
                    }
                    self.work[dest as usize] = self.at(cursor_a).clone();
                    dest -= 1;
                    cursor_a -= 1;
                    length_a -= 1;
                    if length_a == 0 {
                        break 'merge true;
                    }
                }
                min_gallop += 1;
                self.min_gallop = min_gallop;
            }
        };
        if succeed {
            if length_b > 0 {
                Self::copy(&temp, 0, &mut self.work, dest - (length_b - 1), length_b);
            }
        } else {
            // The first item of b goes at the front.
            dest -= length_a;
            cursor_a -= length_a;
            self.shift(cursor_a + 1, dest + 1, length_a);
            self.work[dest as usize] = temp[cursor_temp as usize].clone();
        }
    }
}
