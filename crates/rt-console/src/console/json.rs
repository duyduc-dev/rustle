//! `JSON.parse`: the host parses the text, and what it makes is checked against the
//! type that the program wants, which is a `FromJson` here.
//!
//! A mismatch says where it is, as `$.items[2].name`, so that the error can too.

use super::{Copier, JsValue, Log};
use crate::__rt::{Array, Error, Record, Str, Tuple};
use wasm_bindgen::JsCast;

/// Why a value is not what was wanted, and where in the whole it is.
pub struct Mismatch {
    path: String,
    message: String,
}

impl Mismatch {
    pub fn new(message: impl Into<String>) -> Mismatch {
        Mismatch {
            path: String::new(),
            message: message.into(),
        }
    }

    /// The same, one level further in: `.name` or `[2]`.
    pub fn under(mut self, step: &str) -> Mismatch {
        self.path.insert_str(0, step);
        self
    }
}

/// What a value is, in the words of a message.
fn describe(value: &JsValue) -> &'static str {
    if value.is_null() {
        "null"
    } else if value.is_undefined() {
        "nothing"
    } else if js_sys::Array::is_array(value) {
        "an array"
    } else if value.as_f64().is_some() {
        "a number"
    } else if value.as_string().is_some() {
        "a string"
    } else if value.as_bool().is_some() {
        "a boolean"
    } else {
        "an object"
    }
}

fn expected(what: &str, value: &JsValue) -> Mismatch {
    Mismatch::new(format!("expected {what}, found {}", describe(value)))
}

/// A type that a JavaScript value can be made into, if it fits.
pub trait FromJson: Sized {
    fn from_json(value: &JsValue) -> Result<Self, Mismatch>;
}

impl FromJson for f64 {
    fn from_json(value: &JsValue) -> Result<f64, Mismatch> {
        value.as_f64().ok_or_else(|| expected("a number", value))
    }
}

impl FromJson for i32 {
    fn from_json(value: &JsValue) -> Result<i32, Mismatch> {
        let number = value
            .as_f64()
            .ok_or_else(|| expected("a whole number", value))?;
        if number.fract() == 0.0 && number >= f64::from(i32::MIN) && number <= f64::from(i32::MAX) {
            Ok(number as i32)
        } else {
            let message = format!("expected an `i32`, found {number}");
            Err(Mismatch::new(message))
        }
    }
}

impl FromJson for bool {
    fn from_json(value: &JsValue) -> Result<bool, Mismatch> {
        value.as_bool().ok_or_else(|| expected("a boolean", value))
    }
}

impl FromJson for Str {
    fn from_json(value: &JsValue) -> Result<Str, Mismatch> {
        match value.dyn_ref::<js_sys::JsString>() {
            Some(text) => Ok(from_js_string(text)),
            None => Err(expected("a string", value)),
        }
    }
}

/// A JavaScript string, with its code units kept as they are.
fn from_js_string(text: &js_sys::JsString) -> Str {
    let units = (0..text.length())
        .map(|at| text.char_code_at(at) as u16)
        .collect();
    Str::from_units(units)
}

impl<T: FromJson + Clone> FromJson for Array<T> {
    fn from_json(value: &JsValue) -> Result<Array<T>, Mismatch> {
        if !js_sys::Array::is_array(value) {
            return Err(expected("an array", value));
        }
        let list: &js_sys::Array = value.unchecked_ref();
        let mut items = Vec::with_capacity(list.length() as usize);
        for at in 0..list.length() {
            let item = T::from_json(&list.get(at)).map_err(|e| e.under(&format!("[{at}]")))?;
            items.push(item);
        }
        Ok(Array::from_vec(items))
    }
}

/// `null` is `None`; anything else must be a `T`.
impl<T: FromJson> FromJson for Option<T> {
    fn from_json(value: &JsValue) -> Result<Option<T>, Mismatch> {
        if value.is_null() {
            Ok(None)
        } else {
            T::from_json(value).map(Some)
        }
    }
}

impl<V: FromJson + Clone + 'static> FromJson for Record<V> {
    fn from_json(value: &JsValue) -> Result<Record<V>, Mismatch> {
        expect_object(value)?;
        let object: &js_sys::Object = value.unchecked_ref();
        let record = Record::new();
        for key in js_sys::Object::keys(object).iter() {
            let text: String = js_sys::JsString::from(key.clone()).into();
            let item = js_sys::Reflect::get(value, &key).unwrap_or(JsValue::UNDEFINED);
            let item = V::from_json(&item).map_err(|e| e.under(&format!(".{text}")))?;
            record.set(from_js_string(&js_sys::JsString::from(key)), item);
        }
        Ok(record)
    }
}

/// `[a, b]`, `[a, b, c]` and `[a, b, c, d]`: an array of exactly that many items.
fn items_of(value: &JsValue, count: usize) -> Result<js_sys::Array, Mismatch> {
    if !js_sys::Array::is_array(value) {
        return Err(expected("an array", value));
    }
    let list: js_sys::Array = value.clone().unchecked_into();
    if list.length() as usize != count {
        let message = format!(
            "expected an array of {count} items, found {}",
            list.length()
        );
        return Err(Mismatch::new(message));
    }
    Ok(list)
}

fn item<T: FromJson>(list: &js_sys::Array, at: u32) -> Result<T, Mismatch> {
    T::from_json(&list.get(at)).map_err(|e| e.under(&format!("[{at}]")))
}

impl<A: FromJson + Clone, B: FromJson + Clone> FromJson for Tuple<(A, B)> {
    fn from_json(value: &JsValue) -> Result<Self, Mismatch> {
        let list = items_of(value, 2)?;
        Ok(Tuple::<(A, B)>::new(item(&list, 0)?, item(&list, 1)?))
    }
}

impl<A: FromJson + Clone, B: FromJson + Clone, C: FromJson + Clone> FromJson for Tuple<(A, B, C)> {
    fn from_json(value: &JsValue) -> Result<Self, Mismatch> {
        let list = items_of(value, 3)?;
        Ok(Tuple::<(A, B, C)>::new(
            item(&list, 0)?,
            item(&list, 1)?,
            item(&list, 2)?,
        ))
    }
}

impl<A: FromJson + Clone, B: FromJson + Clone, C: FromJson + Clone, D: FromJson + Clone> FromJson
    for Tuple<(A, B, C, D)>
{
    fn from_json(value: &JsValue) -> Result<Self, Mismatch> {
        let list = items_of(value, 4)?;
        Ok(Tuple::<(A, B, C, D)>::new(
            item(&list, 0)?,
            item(&list, 1)?,
            item(&list, 2)?,
            item(&list, 3)?,
        ))
    }
}

/// A check made on the JavaScript value before it is turned into a Rust one: for
/// the types whose Rust form allows more than they do, a text that must be one of
/// a few, or an enum. What it finds wrong is reported in the same way.
pub type Check = dyn Fn(&JsValue) -> Result<(), Mismatch>;

fn quoted(allowed: &[&str]) -> String {
    let all: Vec<String> = allowed.iter().map(|text| format!("\"{text}\"")).collect();
    all.join(" or ")
}

/// A string that is one of these.
pub fn check_texts(value: &JsValue, allowed: &[&str]) -> Result<(), Mismatch> {
    let Some(found) = value.as_string() else {
        return Err(expected("a string", value));
    };
    if allowed.contains(&found.as_str()) {
        return Ok(());
    }
    let message = format!("expected {}, found \"{found}\"", quoted(allowed));
    Err(Mismatch::new(message))
}

/// A number that is one of these.
pub fn check_numbers(value: &JsValue, allowed: &[i32]) -> Result<(), Mismatch> {
    let Some(found) = value.as_f64() else {
        return Err(expected("a number", value));
    };
    if allowed.iter().any(|number| f64::from(*number) == found) {
        return Ok(());
    }
    let all: Vec<String> = allowed.iter().map(ToString::to_string).collect();
    let message = format!("expected {}, found {found}", all.join(" or "));
    Err(Mismatch::new(message))
}

/// Each item of an array. What is not an array is for `from_json` to report.
pub fn check_each(value: &JsValue, check: &Check) -> Result<(), Mismatch> {
    if js_sys::Array::is_array(value) {
        let list: &js_sys::Array = value.unchecked_ref();
        for at in 0..list.length() {
            check(&list.get(at)).map_err(|e| e.under(&format!("[{at}]")))?;
        }
    }
    Ok(())
}

/// Something that may be `null`, which then needs no check.
pub fn check_some(value: &JsValue, check: &Check) -> Result<(), Mismatch> {
    if value.is_null() {
        Ok(())
    } else {
        check(value)
    }
}

/// Each value of an object.
pub fn check_values(value: &JsValue, check: &Check) -> Result<(), Mismatch> {
    if value.is_object() && !js_sys::Array::is_array(value) {
        let object: &js_sys::Object = value.unchecked_ref();
        for key in js_sys::Object::keys(object).iter() {
            let text: String = js_sys::JsString::from(key.clone()).into();
            let item = js_sys::Reflect::get(value, &key).unwrap_or(JsValue::UNDEFINED);
            check(&item).map_err(|e| e.under(&format!(".{text}")))?;
        }
    }
    Ok(())
}

/// The items of an array of exactly this many, each with its check.
pub fn check_items(value: &JsValue, checks: &[&Check]) -> Result<(), Mismatch> {
    if js_sys::Array::is_array(value) {
        let list: &js_sys::Array = value.unchecked_ref();
        if list.length() as usize == checks.len() {
            for (at, check) in checks.iter().enumerate() {
                check(&list.get(at as u32)).map_err(|e| e.under(&format!("[{at}]")))?;
            }
        }
    }
    Ok(())
}

/// Is this an object that has properties, and not an array?
pub fn expect_object(value: &JsValue) -> Result<(), Mismatch> {
    if value.is_object() && !js_sys::Array::is_array(value) {
        Ok(())
    } else {
        Err(expected("an object", value))
    }
}

/// A value that is none of the types a union holds.
pub fn expected_one_of(what: &str, value: &JsValue) -> Mismatch {
    expected(what, value)
}

/// Which of these `kind` texts an object has, for a union of objects told apart by
/// it: the position in `tags`.
pub fn kind_index(object: &JsValue, field: &str, tags: &[&str]) -> Result<usize, Mismatch> {
    expect_object(object)?;
    let value = js_sys::Reflect::get(object, &JsValue::from_str(field)).unwrap_or_default();
    if let Some(found) = value.as_string()
        && let Some(at) = tags.iter().position(|tag| *tag == found)
    {
        return Ok(at);
    }
    let all: Vec<String> = tags.iter().map(|tag| format!("\"{tag}\"")).collect();
    let message = format!("expected `{field}` to be {}", all.join(" or "));
    Err(Mismatch::new(message).under(&format!(".{field}")))
}

/// The same as `member`, with a check made on the value first.
pub fn member_checked<T: FromJson>(
    object: &JsValue,
    key: &str,
    check: &Check,
) -> Result<T, Mismatch> {
    let value = js_sys::Reflect::get(object, &JsValue::from_str(key)).unwrap_or(JsValue::UNDEFINED);
    if value.is_undefined() {
        return Err(Mismatch::new("the property is missing").under(&format!(".{key}")));
    }
    check(&value).map_err(|e| e.under(&format!(".{key}")))?;
    T::from_json(&value).map_err(|e| e.under(&format!(".{key}")))
}

/// The same as `optional_member`, with a check made on the value first.
pub fn optional_member_checked<T: FromJson>(
    object: &JsValue,
    key: &str,
    check: &Check,
) -> Result<Option<T>, Mismatch> {
    let value = js_sys::Reflect::get(object, &JsValue::from_str(key)).unwrap_or(JsValue::UNDEFINED);
    if value.is_undefined() {
        return Ok(None);
    }
    check(&value).map_err(|e| e.under(&format!(".{key}")))?;
    T::from_json(&value)
        .map(Some)
        .map_err(|e| e.under(&format!(".{key}")))
}

/// The property `key` of an object, as a `T`. It must be there.
pub fn member<T: FromJson>(object: &JsValue, key: &str) -> Result<T, Mismatch> {
    let value = js_sys::Reflect::get(object, &JsValue::from_str(key)).unwrap_or(JsValue::UNDEFINED);
    if value.is_undefined() {
        return Err(Mismatch::new("the property is missing").under(&format!(".{key}")));
    }
    T::from_json(&value).map_err(|e| e.under(&format!(".{key}")))
}

/// The property `key`, if it is there: a property written `key?: T` may not be.
pub fn optional_member<T: FromJson>(object: &JsValue, key: &str) -> Result<Option<T>, Mismatch> {
    let value = js_sys::Reflect::get(object, &JsValue::from_str(key)).unwrap_or(JsValue::UNDEFINED);
    if value.is_undefined() {
        return Ok(None);
    }
    T::from_json(&value)
        .map(Some)
        .map_err(|e| e.under(&format!(".{key}")))
}

/// `JSON.parse(text)`, as a `T`. The host's own `JSON.parse` reads the text, so
/// it is the host that says what is wrong with it, as a `SyntaxError`. A text that
/// is JSON but not a `T` is a `TypeError`.
#[track_caller]
pub fn parse<T: FromJson>(text: &Str) -> Result<T, Error> {
    parse_checked(text, &|_| Ok(()))
}

/// `parse`, with a check made on what the host read before it is made into a `T`.
#[track_caller]
pub fn parse_checked<T: FromJson>(text: &Str, check: &Check) -> Result<T, Error> {
    let global = js_sys::global();
    let json = js_sys::Reflect::get(&global, &JsValue::from_str("JSON")).unwrap_or_default();
    let parse = js_sys::Reflect::get(&json, &JsValue::from_str("parse")).unwrap_or_default();
    let parse: js_sys::Function = parse.unchecked_into();
    let mut copier = Copier::default();
    let copy = text.copy(&mut copier);
    copier.finish();
    match parse.call1(&json, &copy) {
        Ok(value) => match check(&value).and_then(|()| T::from_json(&value)) {
            Ok(made) => Ok(made),
            Err(mismatch) => {
                let message = format!("JSON.parse: {} at ${}", mismatch.message, mismatch.path);
                Err(Error::new("TypeError", Str::new(&message)))
            }
        },
        Err(thrown) => {
            let message = match thrown.dyn_ref::<js_sys::Error>() {
                Some(error) => from_js_string(&error.message()),
                None => Str::new("invalid JSON"),
            };
            Err(Error::new("SyntaxError", message))
        }
    }
}

/// Which of these flags (`ok: true`) this object has, for a union of objects told
/// apart by a boolean: the position in `flags`.
pub fn flag_index(object: &JsValue, field: &str, flags: &[bool]) -> Result<usize, Mismatch> {
    expect_object(object)?;
    let value = js_sys::Reflect::get(object, &JsValue::from_str(field)).unwrap_or_default();
    if let Some(found) = value.as_bool()
        && let Some(at) = flags.iter().position(|flag| *flag == found)
    {
        return Ok(at);
    }
    let all: Vec<String> = flags.iter().map(|flag| flag.to_string()).collect();
    let message = format!("expected `{field}` to be {}", all.join(" or "));
    Err(Mismatch::new(message).under(&format!(".{field}")))
}

/// Is the flag `field` of this object `expected`?
pub fn expect_flag(object: &JsValue, field: &str, expected: bool) -> Result<(), Mismatch> {
    let value = js_sys::Reflect::get(object, &JsValue::from_str(field)).unwrap_or_default();
    match value.as_bool() {
        Some(found) if found == expected => Ok(()),
        _ => Err(
            Mismatch::new(format!("expected `{field}` to be {expected}"))
                .under(&format!(".{field}")),
        ),
    }
}

/// Is the `kind` of this object the text `tag`?
pub fn expect_kind(object: &JsValue, field: &str, tag: &str) -> Result<(), Mismatch> {
    let value = js_sys::Reflect::get(object, &JsValue::from_str(field)).unwrap_or_default();
    match value.as_string() {
        Some(found) if found == tag => Ok(()),
        _ => Err(Mismatch::new(format!("expected `{field}` to be \"{tag}\""))
            .under(&format!(".{field}"))),
    }
}
