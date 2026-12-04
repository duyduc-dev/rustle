//! Array methods that take a callback.

use super::{Array, Str};

impl<T: Clone> Array<T> {
    /// `for (const i in array)`: "0", "1", ... up to the length now.
    pub fn index_keys(&self) -> Array<Str> {
        Array::from_vec((0..self.length()).map(Str::from).collect())
    }

    // The methods below take a callback. As in JS, each looks at the length once,
    // when it is called: items added during the call are not visited. No borrow is
    // held while the callback runs, so it may use the same array.

    /// `a.forEach(f)`
    // `impl Fn(T, i32) -> R` accepts any closure or function with that shape.
    pub fn for_each<R>(&self, f: impl Fn(T, i32) -> R) {
        for index in 0..self.length() {
            let Some(item) = self.item(index) else {
                break;
            };
            f(item, index);
        }
    }

    /// `a.map(f)`. Stops if the array gets shorter meanwhile: JS would leave holes.
    #[track_caller]
    pub fn map<U: Clone>(&self, f: impl Fn(T, i32) -> U) -> Array<U> {
        let length = self.length();
        let mut results = Vec::with_capacity(length as usize);
        for index in 0..length {
            let Some(item) = self.item(index) else {
                panic!("the array was shortened during map()");
            };
            results.push(f(item, index));
        }
        Array::from_vec(results)
    }

    /// `a.filter(f)`
    pub fn filter(&self, f: impl Fn(T, i32) -> bool) -> Array<T> {
        let mut kept = Vec::new();
        for index in 0..self.length() {
            let Some(item) = self.item(index) else {
                break;
            };
            if f(item.clone(), index) {
                kept.push(item);
            }
        }
        Array::from_vec(kept)
    }

    /// `a.reduce(f, initial)`
    pub fn reduce<U>(&self, f: impl Fn(U, T, i32) -> U, initial: U) -> U {
        let mut total = initial;
        for index in 0..self.length() {
            let Some(item) = self.item(index) else {
                break;
            };
            total = f(total, item, index);
        }
        total
    }

    /// `a.reduce(f)` with no first value: the first item is the total. Stops for
    /// an empty array, where JS throws a `TypeError`.
    #[track_caller]
    pub fn reduce_first(&self, f: impl Fn(T, T, i32) -> T) -> T {
        let Some(mut total) = self.item(0) else {
            panic!("Reduce of empty array with no initial value");
        };
        for index in 1..self.length() {
            let Some(item) = self.item(index) else {
                break;
            };
            total = f(total, item, index);
        }
        total
    }

    /// `a.reduceRight(f)` with no first value: the last item is the total.
    #[track_caller]
    pub fn reduce_right_first(&self, f: impl Fn(T, T, i32) -> T) -> T {
        let Some(mut total) = self
            .length()
            .checked_sub(1)
            .and_then(|last| self.item(last))
        else {
            panic!("Reduce of empty array with no initial value");
        };
        for index in (0..self.length() - 1).rev() {
            if let Some(item) = self.item(index) {
                total = f(total, item, index);
            }
        }
        total
    }

    /// `a.reduceRight(f, initial)`: from the last item to the first. As in JS,
    /// an item that is gone by the time it is reached is passed over.
    pub fn reduce_right<U>(&self, f: impl Fn(U, T, i32) -> U, initial: U) -> U {
        let mut total = initial;
        // `rev` walks a range backwards.
        for index in (0..self.length()).rev() {
            if let Some(item) = self.item(index) {
                total = f(total, item, index);
            }
        }
        total
    }

    /// `a.flatMap(f)`: the items of what `f` gives for each item, in one array.
    /// Each result is copied at once, as in JS.
    pub fn flat_map<U: Clone>(&self, f: impl Fn(T, i32) -> Array<U>) -> Array<U> {
        let mut all = Vec::new();
        for index in 0..self.length() {
            let Some(item) = self.item(index) else {
                break;
            };
            all.extend_from_slice(&f(item, index).items.borrow());
        }
        Array::from_vec(all)
    }

    /// `a.some(f)`
    pub fn some(&self, f: impl Fn(T, i32) -> bool) -> bool {
        for index in 0..self.length() {
            match self.item(index) {
                Some(item) if f(item.clone(), index) => return true,
                Some(_) => {}
                None => break,
            }
        }
        false
    }

    /// `a.every(f)`
    pub fn every(&self, f: impl Fn(T, i32) -> bool) -> bool {
        !self.some(|item, index| !f(item, index))
    }

    /// `a.find(f)`, with `None` where JS gives `undefined`. Stops if the array
    /// gets shorter meanwhile: JS would pass `undefined` to the callback.
    #[track_caller]
    pub fn find(&self, f: impl Fn(T, i32) -> bool) -> Option<T> {
        for index in 0..self.length() {
            let Some(item) = self.item(index) else {
                panic!("the array was shortened during find()");
            };
            if f(item.clone(), index) {
                return Some(item);
            }
        }
        None
    }

    /// `a.findIndex(f)`. Stops if the array gets shorter meanwhile: JS would pass
    /// `undefined` to the callback.
    #[track_caller]
    pub fn find_index(&self, f: impl Fn(T, i32) -> bool) -> i32 {
        for index in 0..self.length() {
            let Some(item) = self.item(index) else {
                panic!("the array was shortened during findIndex()");
            };
            if f(item, index) {
                return index;
            }
        }
        -1
    }

    /// `a.findLast(f)`: like `find`, from the last item.
    #[track_caller]
    pub fn find_last(&self, f: impl Fn(T, i32) -> bool) -> Option<T> {
        for index in (0..self.length()).rev() {
            let Some(item) = self.item(index) else {
                panic!("the array was shortened during findLast()");
            };
            if f(item.clone(), index) {
                return Some(item);
            }
        }
        None
    }

    /// `a.findLastIndex(f)`
    #[track_caller]
    pub fn find_last_index(&self, f: impl Fn(T, i32) -> bool) -> i32 {
        for index in (0..self.length()).rev() {
            let Some(item) = self.item(index) else {
                panic!("the array was shortened during findLastIndex()");
            };
            if f(item, index) {
                return index;
            }
        }
        -1
    }
}
