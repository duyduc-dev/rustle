//! The tsrs runtime library: what generated code needs beyond plain Rust.
//!
//! `tsrs build` copies this file into the crates it generates, so it must stay
//! a single file.
#![allow(dead_code)]

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::fmt;
use std::rc::Rc;

/// A string that behaves like a JavaScript string.
///
/// It is stored as UTF-16, so `length` and indexing mean the same as in JS.
/// (Rust's own `String` is UTF-8.) Cloning is cheap: clones share the text
/// through an `Rc` until one of them is appended to.
// `derive` writes the copying code for us.
#[derive(Clone)]
pub struct Str {
    text: Text,
}

#[derive(Clone)]
enum Text {
    /// Exactly one code unit, kept in place. `s[i]` and literals such as `"a"`
    /// therefore need no memory allocation.
    One([u16; 1]),
    Shared(Rc<Vec<u16>>),
}

impl Str {
    pub fn new(text: &str) -> Str {
        let mut units = text.encode_utf16();
        if let (Some(unit), None) = (units.next(), units.next()) {
            return Str::one(unit);
        }
        // UTF-16 never needs more units than UTF-8 needs bytes.
        let mut units = Vec::with_capacity(text.len());
        units.extend(text.encode_utf16());
        Str::from_units(units)
    }

    /// From UTF-16 code units, which may include unpaired surrogates.
    pub fn from_units(units: Vec<u16>) -> Str {
        Str {
            text: Text::Shared(Rc::new(units)),
        }
    }

    fn one(unit: u16) -> Str {
        Str {
            text: Text::One([unit]),
        }
    }

    pub fn units(&self) -> &[u16] {
        match &self.text {
            Text::One(unit) => unit,
            Text::Shared(units) => units,
        }
    }

    /// `s.length`
    pub fn length(&self) -> i32 {
        // JS engines cap strings well below this.
        i32::try_from(self.units().len()).expect("string is too long")
    }

    /// `a + b + ...`, with one allocation however many parts there are.
    pub fn concat(parts: &[&Str]) -> Str {
        let total = parts.iter().map(|part| part.units().len()).sum();
        let mut units = Vec::with_capacity(total);
        for part in parts {
            units.extend_from_slice(part.units());
        }
        Str::from_units(units)
    }

    /// `s += other`
    pub fn append(&mut self, other: Str) {
        match &mut self.text {
            // `make_mut` gives write access, copying the text first only if
            // another `Str` still shares it. Repeated appends therefore stay fast.
            Text::Shared(units) => Rc::make_mut(units).extend_from_slice(other.units()),
            Text::One(_) => *self = Str::concat(&[&*self, &other]),
        }
    }

    /// `s[index]`. Stops where JS would give `undefined`.
    // `impl Index` accepts any type that implements `Index`: `i32` and `f64`.
    // `track_caller` makes a stop here report the line that called this method.
    #[track_caller]
    pub fn get(&self, index: impl Index) -> Str {
        let units = self.units();
        Str::one(units[index.position(units.len())])
    }

    /// `s.slice(start, end)`
    pub fn slice(&self, start: impl Into<f64>, end: impl Into<f64>) -> Str {
        let start = self.slice_bound(start.into());
        let end = self.slice_bound(end.into());
        match self.units().get(start..end) {
            Some([unit]) => Str::one(*unit),
            Some(units) => Str::from_units(units.to_vec()),
            // The end comes before the start.
            None => Str::from_units(Vec::new()),
        }
    }

    /// `s.slice(start)`
    pub fn slice_from(&self, start: impl Into<f64>) -> Str {
        self.slice(start, self.length())
    }

    /// Where a `slice` argument points, by the rules of JS: fractions are
    /// dropped, negative values count from the end, and the result is kept
    /// within the string.
    fn slice_bound(&self, value: f64) -> usize {
        let length = self.units().len() as f64;
        let whole = if value.is_nan() { 0.0 } else { value.trunc() };
        let from_start = if whole < 0.0 { length + whole } else { whole };
        from_start.clamp(0.0, length) as usize
    }
}

/// A JavaScript array.
///
/// Cloning an `Array` gives another handle to the same items, like `const b = a`
/// in TS: `Rc` shares them, and `RefCell` lets any handle change them. Each method
/// borrows the items only while it runs, so calls can be nested freely, as in
/// `a.push(a.get(0))`.
// `<T>` is a generic type parameter, as in TS. `T: Clone` below means the items
// can be copied, which for strings and arrays copies only the handle.
#[derive(Clone)]
pub struct Array<T> {
    items: Rc<RefCell<Vec<T>>>,
}

impl<T: Clone> Default for Array<T> {
    fn default() -> Array<T> {
        Array::new()
    }
}

impl<T: Clone> Array<T> {
    /// `[]`
    pub fn new() -> Array<T> {
        Array::from_vec(Vec::new())
    }

    /// `[a, b, c]`
    pub fn from_vec(items: Vec<T>) -> Array<T> {
        Array {
            items: Rc::new(RefCell::new(items)),
        }
    }

    /// `a.length`
    pub fn length(&self) -> i32 {
        i32::try_from(self.items.borrow().len()).expect("array is too long")
    }

    /// `a[index]`. Stops where JS would give `undefined`.
    #[track_caller]
    pub fn get(&self, index: impl Index) -> T {
        let items = self.items.borrow();
        items[index.position(items.len())].clone()
    }

    /// `a[index] = value`. Stops where JS would make the array longer.
    #[track_caller]
    pub fn set(&self, index: impl Index, value: T) {
        let mut items = self.items.borrow_mut();
        let position = index.position(items.len());
        items[position] = value;
    }

    /// `a.push(value)`, which returns the new length.
    pub fn push(&self, value: T) -> i32 {
        self.items.borrow_mut().push(value);
        self.length()
    }

    /// `a.pop()` where the result is used. Stops if there is nothing to return.
    #[track_caller]
    pub fn pop(&self) -> T {
        let last = self.items.borrow_mut().pop();
        match last {
            Some(item) => item,
            None => panic!("pop() on an empty array has no value"),
        }
    }

    /// `a.pop();` on its own, which is allowed on an empty array.
    pub fn remove_last(&self) {
        self.items.borrow_mut().pop();
    }

    /// `for (const item of a)`
    pub fn iter(&self) -> ArrayIter<T> {
        ArrayIter {
            array: self.clone(),
            next: 0,
        }
    }
}

/// Walks an array the way JS does: by position, looking at the current length each
/// time, so items added during the loop are visited too.
pub struct ArrayIter<T> {
    array: Array<T>,
    next: usize,
}

// Implementing the `Iterator` trait is what makes `for x in ...` work.
impl<T: Clone> Iterator for ArrayIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        let item = self.array.items.borrow().get(self.next).cloned();
        self.next += 1;
        item
    }
}

/// A changeable field of an object, for values that cannot go in a `Cell`.
///
/// Like `Cell`, it hands out copies and never a borrow, so reading and writing a
/// field cannot get in each other's way.
pub struct Field<T> {
    value: RefCell<T>,
}

impl<T: Clone> Field<T> {
    pub fn new(value: T) -> Field<T> {
        Field {
            value: RefCell::new(value),
        }
    }

    /// `object.field`. Cloning a string, array or object copies only a handle.
    pub fn get(&self) -> T {
        self.value.borrow().clone()
    }

    /// `object.field = value`
    pub fn set(&self, value: T) {
        // The old value is dropped after the borrow has ended.
        let old = self.value.replace(value);
        drop(old);
    }

    /// Moves the value out, leaving an empty one (`None` or `[]`). Used while an
    /// object is being freed.
    pub fn take(&mut self) -> T
    where
        T: Default,
    {
        std::mem::take(self.value.get_mut())
    }
}

/// How many `release` calls may be nested before the rest is put aside.
const NESTED_RELEASES: u32 = 200;

// Values that exist once per thread. A Wasm module has a single thread, so these
// are its globals. `Box<dyn Any>` holds a value of any type.
thread_local! {
    static RELEASE_DEPTH: Cell<u32> = const { Cell::new(0) };
    static RELEASE_LATER: RefCell<Vec<Box<dyn Any>>> = const { RefCell::new(Vec::new()) };
}

/// Frees a value held by an object that is itself being freed, without letting
/// the calls nest forever: a linked list of a million objects would otherwise
/// overflow the stack.
pub fn release<T: 'static>(value: T) {
    let depth = RELEASE_DEPTH.get();
    if depth >= NESTED_RELEASES {
        // The outermost call frees it, from a shallow stack.
        RELEASE_LATER.with(|later| later.borrow_mut().push(Box::new(value)));
        return;
    }
    RELEASE_DEPTH.set(depth + 1);
    drop(value);
    if depth == 0 {
        // Freeing one of these may put more aside.
        while let Some(next) = RELEASE_LATER.with(|later| later.borrow_mut().pop()) {
            drop(next);
        }
    }
    RELEASE_DEPTH.set(depth);
}

/// A value that can index a string or an array.
// A trait lists what several types can do, like an `interface` in TS. Unlike TS,
// each type states how it does it, in an `impl` block.
pub trait Index {
    /// The position it names in something of this length. Stops the program if it
    /// names none.
    fn position(self, length: usize) -> usize;
}

impl Index for f64 {
    #[track_caller]
    fn position(self, length: usize) -> usize {
        if self.fract() == 0.0 && self >= 0.0 && self < length as f64 {
            self as usize
        } else {
            out_of_range(self, length)
        }
    }
}

impl Index for i32 {
    #[inline]
    #[track_caller]
    fn position(self, length: usize) -> usize {
        // As an unsigned number a negative index is huge, so one comparison
        // checks both ends, without any float arithmetic.
        if (self as u32 as usize) < length {
            self as usize
        } else {
            out_of_range(f64::from(self), length)
        }
    }
}

// The return type `!` means this function never returns.
#[track_caller]
fn out_of_range(index: f64, length: usize) -> ! {
    panic!("index {index} is out of range for length {length}");
}

// `==` between strings compares their text, however each one is stored.
impl PartialEq for Str {
    fn eq(&self, other: &Str) -> bool {
        self.units() == other.units()
    }
}

impl Eq for Str {}

/// `s == "text"` when `s` is borrowed.
impl PartialEq<str> for Str {
    fn eq(&self, other: &str) -> bool {
        self.units().iter().copied().eq(other.encode_utf16())
    }
}

/// `s == "text"`, without building a second `Str`.
impl PartialEq<&str> for Str {
    fn eq(&self, other: &&str) -> bool {
        self.units().iter().copied().eq(other.encode_utf16())
    }
}

// `From<T>` is the standard conversion trait: it makes `Str::from(x)` work.
impl From<f64> for Str {
    /// The text JS produces for a number, such as `1e+21` or `NaN`.
    fn from(value: f64) -> Str {
        Str::new(ryu_js::Buffer::new().format(value))
    }
}

impl From<i32> for Str {
    fn from(value: i32) -> Str {
        // Formats into a buffer on the stack, avoiding a temporary `String`.
        Str::new(ryu_js::Buffer::new().format(f64::from(value)))
    }
}

impl From<bool> for Str {
    fn from(value: bool) -> Str {
        Str::new(if value { "true" } else { "false" })
    }
}

/// How a `Str` is shown in Rust error messages.
impl fmt::Debug for Str {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", String::from_utf16_lossy(self.units()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(text: &str) -> Str {
        Str::new(text)
    }

    #[test]
    fn length_counts_utf16_units() {
        assert_eq!(s("").length(), 0);
        assert_eq!(s("héllo").length(), 5);
        assert_eq!(s("😀").length(), 2);
    }

    #[test]
    fn indexing_returns_one_unit() {
        assert_eq!(s("abc").get(1), s("b"));
        // Half of a surrogate pair, as in JS.
        assert_eq!(s("😀").get(0.0).units(), [0xD83D]);
    }

    #[test]
    #[should_panic(expected = "index 3 is out of range for length 3")]
    fn indexing_past_the_end_stops() {
        s("abc").get(3);
    }

    #[test]
    #[should_panic(expected = "index 0.5 is out of range")]
    fn indexing_with_a_fraction_stops() {
        s("abc").get(0.5);
    }

    #[test]
    fn slice_follows_js() {
        let text = s("hello");
        assert_eq!(text.slice(1, 3), s("el"));
        assert_eq!(text.slice(-3, 5), s("llo"));
        assert_eq!(text.slice(1.9, -1.9), s("ell"));
        assert_eq!(text.slice(3, 1), s(""));
        assert_eq!(text.slice(f64::NAN, f64::INFINITY), s("hello"));
        assert_eq!(text.slice_from(-100), s("hello"));
        assert_eq!(text.slice_from(100), s(""));
    }

    #[test]
    fn appending_does_not_change_other_copies() {
        let mut a = s("a");
        let b = a.clone();
        a.append(s("b"));
        a.append(a.clone());
        assert_eq!(a, s("abab"));
        assert_eq!(b, s("a"));
    }

    #[test]
    fn equality_ignores_how_text_is_stored() {
        let one = s("a");
        let shared = Str::from_units(vec![97]);
        assert_eq!(one, shared);
        assert!(one == "a" && shared == "a");
        assert!(one != "ab" && s("") != "a" && s("") == "");
        assert!(s("😀") == "😀");
    }

    #[test]
    fn appending_to_a_single_unit() {
        let mut text = s("abc").get(0);
        text.append(text.clone());
        text.append(s("z"));
        assert_eq!(text, s("aaz"));
        assert_eq!(s("hello").slice(1, 2), s("e"));
    }

    #[test]
    fn integers_are_written_plainly() {
        for value in [0, -7, 100, i32::MAX, i32::MIN] {
            assert_eq!(Str::from(value), s(&value.to_string()));
        }
    }

    #[test]
    fn arrays_are_shared() {
        let a = Array::from_vec(vec![1.0]);
        let b = a.clone();
        assert_eq!(b.push(2.0), 2);
        b.set(0, a.get(1));
        assert_eq!((a.length(), a.get(0), a.pop()), (2, 2.0, 2.0));
        assert_eq!(b.length(), 1);
    }

    #[test]
    fn an_array_can_hold_itself_in_an_argument() {
        let a = Array::from_vec(vec![7]);
        a.push(a.get(0));
        a.set(0, a.get(0) + a.pop());
        assert_eq!((a.length(), a.get(0)), (1, 14));
    }

    #[test]
    fn iteration_sees_items_added_during_the_loop() {
        let a = Array::from_vec(vec![1]);
        let mut seen = Vec::new();
        for x in a.iter() {
            seen.push(x);
            if x < 4 {
                a.push(x + 1);
            }
        }
        assert_eq!(seen, [1, 2, 3, 4]);
    }

    #[test]
    fn removing_from_an_empty_array_is_allowed() {
        Array::<f64>::new().remove_last();
    }

    #[test]
    #[should_panic(expected = "pop() on an empty array has no value")]
    fn using_the_value_of_an_empty_pop_stops() {
        Array::<f64>::new().pop();
    }

    #[test]
    #[should_panic(expected = "index 1 is out of range for length 1")]
    fn writing_past_the_end_stops() {
        Array::from_vec(vec![1]).set(1, 2);
    }

    #[test]
    fn integer_and_float_indexes_agree() {
        for index in [0, 1, 2] {
            assert_eq!(index.position(3), f64::from(index).position(3));
        }
    }

    #[test]
    #[should_panic(expected = "index -1 is out of range for length 3")]
    fn a_negative_integer_index_stops() {
        s("abc").get(-1);
    }

    #[test]
    #[should_panic(expected = "index -2147483648 is out of range for length 0")]
    fn the_smallest_integer_index_stops() {
        Array::<i32>::new().get(i32::MIN);
    }

    #[test]
    fn a_field_can_be_set_from_its_own_value() {
        let field = Field::new(s("a"));
        field.set(Str::concat(&[&field.get(), &field.get()]));
        assert_eq!(field.get(), s("aa"));
    }

    /// A link in a chain, counting how many have been freed.
    struct Link {
        next: Field<Option<Rc<Link>>>,
        freed: Rc<Cell<u32>>,
    }

    impl Drop for Link {
        fn drop(&mut self) {
            self.freed.set(self.freed.get() + 1);
            release(self.next.take());
        }
    }

    #[test]
    fn a_very_long_chain_is_freed_completely() {
        // Test threads have small stacks: nested drops would overflow this one.
        let freed = Rc::new(Cell::new(0));
        let mut head = None;
        for _ in 0..1_000_000 {
            head = Some(Rc::new(Link {
                next: Field::new(head),
                freed: freed.clone(),
            }));
        }
        drop(head);
        assert_eq!(freed.get(), 1_000_000);
    }

    #[test]
    fn numbers_are_written_as_in_js() {
        let cases = [
            (0.0, "0"),
            (-0.0, "0"),
            (1.5, "1.5"),
            (100.0, "100"),
            (1e21, "1e+21"),
            (1e-7, "1e-7"),
            (0.1 + 0.2, "0.30000000000000004"),
            (f64::NAN, "NaN"),
            (f64::NEG_INFINITY, "-Infinity"),
        ];
        for (value, text) in cases {
            assert_eq!(Str::from(value), s(text));
        }
    }
}
