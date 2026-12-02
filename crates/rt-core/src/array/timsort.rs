//! V8's sort, a port of its TimSort. With a comparison that is not consistent
//! (a `NaN` in `a - b`), JS leaves the order to the engine, so to give what Node
//! gives, every step is the same as V8's: runs are found, short ones are
//! extended by binary insertion, and runs are merged with galloping.

use super::timsort_gallop::{gallop_left, gallop_right};

/// What `compare(a, b)` gave, with `NaN` taken as 0, as V8 does.
pub(super) type Order = f64;

pub(super) struct Sorter<T, F: Fn(&T, &T) -> Order> {
    pub(super) work: Vec<T>,
    pub(super) compare: F,
    /// Base and length of each run not merged yet.
    pub(super) runs: Vec<(isize, isize)>,
    pub(super) min_gallop: isize,
}

pub(super) const MIN_GALLOP: isize = 7;

/// Sorts `items` as V8 does. `compare(a, b) < 0` says that `a` goes first.
pub fn timsort<T: Clone>(items: Vec<T>, compare: impl Fn(&T, &T) -> Order) -> Vec<T> {
    let length = items.len() as isize;
    let mut sorter = Sorter {
        work: items,
        compare,
        runs: Vec::new(),
        min_gallop: MIN_GALLOP,
    };
    if length < 2 {
        return sorter.work;
    }
    // As in V8 14, fewer than 8 items are sorted by binary insertion alone, with
    // no search for runs first. (Node 24's V8 searched first.)
    if length < 8 {
        sorter.binary_insertion(0, 0, length);
        return sorter.work;
    }
    let min_run = min_run_length(length);
    let (mut low, mut remaining) = (0, length);
    while remaining != 0 {
        let mut run = sorter.count_and_make_run(low, low + remaining);
        if run < min_run {
            let forced = min_run.min(remaining);
            sorter.binary_insertion(low, low + run, low + forced);
            run = forced;
        }
        sorter.runs.push((low, run));
        sorter.merge_collapse();
        low += run;
        remaining -= run;
    }
    sorter.merge_force_collapse();
    sorter.work
}

/// The shortest run: `n` itself below 64, else between 32 and 64.
fn min_run_length(mut n: isize) -> isize {
    let mut r = 0;
    while n >= 64 {
        r |= n & 1;
        n >>= 1;
    }
    n + r
}

impl<T: Clone, F: Fn(&T, &T) -> Order> Sorter<T, F> {
    pub(super) fn at(&self, index: isize) -> &T {
        &self.work[index as usize]
    }

    pub(super) fn order(&self, a: &T, b: &T) -> Order {
        let order = (self.compare)(a, b);
        if order.is_nan() { 0.0 } else { order }
    }

    /// Copies `count` items, also where the two places overlap.
    pub(super) fn copy(from: &[T], source: isize, into: &mut [T], target: isize, count: isize) {
        if source < target {
            for i in (0..count).rev() {
                into[(target + i) as usize] = from[(source + i) as usize].clone();
            }
        } else {
            for i in 0..count {
                into[(target + i) as usize] = from[(source + i) as usize].clone();
            }
        }
    }

    /// Like `copy`, inside the work array.
    pub(super) fn shift(&mut self, source: isize, target: isize, count: isize) {
        if source < target {
            for i in (0..count).rev() {
                self.work[(target + i) as usize] = self.work[(source + i) as usize].clone();
            }
        } else {
            for i in 0..count {
                self.work[(target + i) as usize] = self.work[(source + i) as usize].clone();
            }
        }
    }

    /// The length of the run at `low`, turned so that it ascends.
    fn count_and_make_run(&mut self, low_arg: isize, high: isize) -> isize {
        let low = low_arg + 1;
        if low == high {
            return 1;
        }
        let mut run = 2;
        let descending = self.order(self.at(low), self.at(low - 1)) < 0.0;
        let mut previous = low;
        for index in (low + 1)..high {
            let order = self.order(self.at(index), self.at(previous));
            if descending {
                if order >= 0.0 {
                    break;
                }
            } else if order < 0.0 {
                break;
            }
            previous = index;
            run += 1;
        }
        if descending {
            self.work[low_arg as usize..(low_arg + run) as usize].reverse();
        }
        run
    }

    /// Sorts `low..high`, where `low..start` is sorted already.
    fn binary_insertion(&mut self, low: isize, start_arg: isize, high: isize) {
        let mut start = if low == start_arg {
            start_arg + 1
        } else {
            start_arg
        };
        while start < high {
            let (mut left, mut right) = (low, start);
            let pivot = self.at(right).clone();
            while left < right {
                let mid = left + ((right - left) >> 1);
                if self.order(&pivot, self.at(mid)) < 0.0 {
                    right = mid;
                } else {
                    left = mid + 1;
                }
            }
            let mut p = start;
            while p > left {
                self.work[p as usize] = self.work[(p - 1) as usize].clone();
                p -= 1;
            }
            self.work[left as usize] = pivot;
            start += 1;
        }
    }

    /// Does the run at `n` outweigh the two after it?
    fn invariant(&self, n: usize) -> bool {
        n < 2 || self.runs[n - 2].1 > self.runs[n - 1].1 + self.runs[n].1
    }

    fn merge_collapse(&mut self) {
        while self.runs.len() > 1 {
            let mut n = self.runs.len() - 2;
            if !self.invariant(n + 1) || !self.invariant(n) {
                if self.runs[n - 1].1 < self.runs[n + 1].1 {
                    n -= 1;
                }
                self.merge_at(n);
            } else if self.runs[n].1 <= self.runs[n + 1].1 {
                self.merge_at(n);
            } else {
                break;
            }
        }
    }

    fn merge_force_collapse(&mut self) {
        while self.runs.len() > 1 {
            let mut n = self.runs.len() - 2;
            if n > 0 && self.runs[n - 1].1 < self.runs[n + 1].1 {
                n -= 1;
            }
            self.merge_at(n);
        }
    }

    fn merge_at(&mut self, i: usize) {
        let (mut base_a, mut length_a) = self.runs[i];
        let (base_b, mut length_b) = self.runs[i + 1];
        self.runs[i].1 = length_a + length_b;
        self.runs.remove(i + 1);
        // Where does the first item of b go in a? Before it, a stays as it is.
        let key = self.at(base_b).clone();
        let k = gallop_right(self, &self.work, &key, base_a, length_a, 0);
        base_a += k;
        length_a -= k;
        if length_a == 0 {
            return;
        }
        // Where does the last item of a go in b? After it, b stays as it is.
        let key = self.at(base_a + length_a - 1).clone();
        length_b = gallop_left(self, &self.work, &key, base_b, length_b, length_b - 1);
        if length_b == 0 {
            return;
        }
        if length_a <= length_b {
            self.merge_low(base_a, length_a, base_b, length_b);
        } else {
            self.merge_high(base_a, length_a, base_b, length_b);
        }
    }
}
