//! V8's sort, a port of its TimSort. With a comparison that is not consistent
//! (a `NaN` in `a - b`), JS leaves the order to the engine, so to give what Node
//! gives, every step is the same as V8's: runs are found, short ones are
//! extended by binary insertion, and runs are merged with galloping.

/// What `compare(a, b)` gave, with `NaN` taken as 0, as V8 does.
type Order = f64;

struct Sorter<T, F: Fn(&T, &T) -> Order> {
    work: Vec<T>,
    compare: F,
    /// Base and length of each run not merged yet.
    runs: Vec<(isize, isize)>,
    min_gallop: isize,
}

const MIN_GALLOP: isize = 7;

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
    fn at(&self, index: isize) -> &T {
        &self.work[index as usize]
    }

    fn order(&self, a: &T, b: &T) -> Order {
        let order = (self.compare)(a, b);
        if order.is_nan() { 0.0 } else { order }
    }

    /// Copies `count` items, also where the two places overlap.
    fn copy(from: &[T], source: isize, into: &mut [T], target: isize, count: isize) {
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
    fn shift(&mut self, source: isize, target: isize, count: isize) {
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

    fn merge_low(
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

    fn merge_high(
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

/// Where `key` goes in the sorted `array[base..base + length]`, before the items
/// equal to it. `hint` is where to start looking.
fn gallop_left<T: Clone, F: Fn(&T, &T) -> Order>(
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
fn gallop_right<T: Clone, F: Fn(&T, &T) -> Order>(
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
