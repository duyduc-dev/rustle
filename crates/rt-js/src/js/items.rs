//! The kinds of item an array can hold when it passes to or from JavaScript.

use super::{str_from_js, str_to_js};
use crate::__rt::Str;
use wasm_bindgen::prelude::*;

// Whole arrays of numbers and booleans cross at once: one call into JavaScript,
// not one for each item.
#[wasm_bindgen(inline_js = r#"
// Fills `out`. Returns where the first item of another kind is, or -1.
export function __tsrs_read_numbers(array, out) {
  for (let i = 0; i < out.length; i++) {
    const item = array[i];
    if (typeof item !== 'number') return i;
    out[i] = item;
  }
  return -1;
}
export function __tsrs_read_booleans(array, out) {
  for (let i = 0; i < out.length; i++) {
    const item = array[i];
    if (typeof item !== 'boolean') return i;
    out[i] = item ? 1 : 0;
  }
  return -1;
}
// `items` is an array, or a view of numbers in the Wasm memory. `false` if the
// array does not let itself be changed, such as a frozen one.
export function __tsrs_write(array, items) {
  try {
    for (let i = 0; i < items.length; i++) array[i] = items[i];
    array.length = items.length;
    return true;
  } catch {
    return false;
  }
}
export function __tsrs_copy(items) {
  const array = [];
  for (let i = 0; i < items.length; i++) array.push(items[i]);
  return array;
}
export function __tsrs_booleans(items) {
  const array = [];
  for (let i = 0; i < items.length; i++) array.push(items[i] !== 0);
  return array;
}
"#)]
extern "C" {
    fn __tsrs_read_numbers(array: &js_sys::Array, out: &mut [f64]) -> i32;
    fn __tsrs_read_booleans(array: &js_sys::Array, out: &mut [u8]) -> i32;
    fn __tsrs_booleans(items: &[u8]) -> js_sys::Array;
    // One JavaScript function can be declared for each type it is given.
    #[wasm_bindgen(js_name = __tsrs_write)]
    fn write_array(array: &js_sys::Array, items: &js_sys::Array) -> bool;
    #[wasm_bindgen(js_name = __tsrs_write)]
    fn write_numbers(array: &js_sys::Array, items: &[f64]) -> bool;
    #[wasm_bindgen(js_name = __tsrs_write)]
    fn write_integers(array: &js_sys::Array, items: &[i32]) -> bool;
    #[wasm_bindgen(js_name = __tsrs_copy)]
    fn copy_numbers(items: &[f64]) -> js_sys::Array;
    #[wasm_bindgen(js_name = __tsrs_copy)]
    fn copy_integers(items: &[i32]) -> js_sys::Array;
}

/// How one kind of item passes between JavaScript and Rust.
// A trait is like a TS interface. Each type below says how it does these.
pub trait Item: Clone {
    /// The items of `array`, or what is wrong with one of them.
    fn read(array: &js_sys::Array) -> Result<Vec<Self>, String>;
    /// A new JavaScript array of these.
    fn new_array(items: &[Self]) -> js_sys::Array;
    /// Is this item still what it was?
    fn unchanged(&self, before: &Self) -> bool;

    /// Makes `array` hold these items. `false` if it cannot be changed.
    fn write(array: &js_sys::Array, items: &[Self]) -> bool {
        write_array(array, &Self::new_array(items))
    }
}

impl Item for f64 {
    fn read(array: &js_sys::Array) -> Result<Vec<f64>, String> {
        let mut items = vec![0.0; array.length() as usize];
        match __tsrs_read_numbers(array, &mut items) {
            -1 => Ok(items),
            at => Err(format!("expected a number at index {at}")),
        }
    }

    fn new_array(items: &[f64]) -> js_sys::Array {
        copy_numbers(items)
    }

    fn write(array: &js_sys::Array, items: &[f64]) -> bool {
        write_numbers(array, items)
    }

    fn unchanged(&self, before: &f64) -> bool {
        // By the bits, which tell -0 from 0 and find `NaN` equal to itself.
        self.to_bits() == before.to_bits()
    }
}

impl Item for i32 {
    fn read(array: &js_sys::Array) -> Result<Vec<i32>, String> {
        let numbers = f64::read(array)?;
        let whole = |(at, number): (usize, f64)| {
            // A number outside the range of `i32` does not survive the trip.
            if f64::from(number as i32) == number {
                Ok(number as i32)
            } else {
                Err(format!("expected an i32, got {number} at index {at}"))
            }
        };
        // Collecting `Result`s stops at the first `Err`.
        numbers.into_iter().enumerate().map(whole).collect()
    }

    fn new_array(items: &[i32]) -> js_sys::Array {
        copy_integers(items)
    }

    fn write(array: &js_sys::Array, items: &[i32]) -> bool {
        write_integers(array, items)
    }

    fn unchanged(&self, before: &i32) -> bool {
        self == before
    }
}

impl Item for bool {
    fn read(array: &js_sys::Array) -> Result<Vec<bool>, String> {
        let mut items = vec![0; array.length() as usize];
        match __tsrs_read_booleans(array, &mut items) {
            -1 => Ok(items.into_iter().map(|item| item != 0).collect()),
            at => Err(format!("expected a boolean at index {at}")),
        }
    }

    fn new_array(items: &[bool]) -> js_sys::Array {
        let bytes: Vec<u8> = items.iter().map(|&item| u8::from(item)).collect();
        __tsrs_booleans(&bytes)
    }

    fn unchanged(&self, before: &bool) -> bool {
        self == before
    }
}

impl Item for Str {
    fn read(array: &js_sys::Array) -> Result<Vec<Str>, String> {
        (0..array.length())
            .map(|at| {
                let item = array.get(at);
                if item.is_string() {
                    Ok(str_from_js(item.unchecked_into()))
                } else {
                    Err(format!("expected a string at index {at}"))
                }
            })
            .collect()
    }

    fn new_array(items: &[Str]) -> js_sys::Array {
        items.iter().map(str_to_js).collect()
    }

    fn unchanged(&self, before: &Str) -> bool {
        self == before
    }
}
