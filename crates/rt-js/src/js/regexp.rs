//! `RegExp`: the host's own, so that every answer is JavaScript's. A value is a
//! reference, as in JS: a copy shares the same object and its `lastIndex`.

use super::strings::{str_from_js, str_to_js};
use crate::__rt::{Array, Str};
use std::rc::Rc;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};

#[derive(Clone)]
pub struct RegExp(Rc<JsValue>);

/// `target.name(...args)`, through the host.
#[track_caller]
pub(super) fn call(target: &JsValue, name: &str, args: &[JsValue]) -> JsValue {
    // `Reflect.get` refuses a text, so its methods come from `String.prototype`.
    let holder = if target.is_string() {
        let string = js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("String"));
        js_sys::Reflect::get(&string.unwrap_or_default(), &JsValue::from_str("prototype"))
            .unwrap_or_default()
    } else {
        target.clone()
    };
    let method = js_sys::Reflect::get(&holder, &JsValue::from_str(name)).unwrap_or_default();
    let method: js_sys::Function = method.unchecked_into();
    let list = js_sys::Array::new();
    for arg in args {
        list.push(arg);
    }
    match method.apply(target, &list) {
        Ok(value) => value,
        Err(error) => panic!("{}", describe(&error)),
    }
}

/// What the host threw, as text: `SyntaxError: Invalid regular expression: ...`.
pub(super) fn describe(error: &JsValue) -> String {
    match error.dyn_ref::<js_sys::Error>() {
        Some(error) => format!("{}: {}", error.name(), error.message()),
        None => "a regular expression failed".to_string(),
    }
}

/// A string of the host, from something that is one.
fn text(value: &JsValue) -> Str {
    match value.dyn_ref::<js_sys::JsString>() {
        Some(text) => str_from_js(text.clone()),
        None => Str::new(""),
    }
}

impl RegExp {
    pub fn new(pattern: &Str) -> RegExp {
        RegExp::build(&[str_to_js(pattern).into()])
    }

    pub fn with_flags(pattern: &Str, flags: &Str) -> RegExp {
        RegExp::build(&[str_to_js(pattern).into(), str_to_js(flags).into()])
    }

    fn build(args: &[JsValue]) -> RegExp {
        let constructor = js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("RegExp"))
            .unwrap_or_default();
        let constructor: js_sys::Function = constructor.unchecked_into();
        let list = js_sys::Array::new();
        for arg in args {
            list.push(arg);
        }
        match js_sys::Reflect::construct(&constructor, &list) {
            Ok(made) => RegExp(Rc::new(made)),
            Err(error) => panic!("{}", describe(&error)),
        }
    }

    /// `regexp.source` or `regexp.flags`.
    pub fn text_property(&self, name: &str) -> Str {
        let value = js_sys::Reflect::get(&self.0, &JsValue::from_str(name)).unwrap_or_default();
        text(&value)
    }

    /// `regexp.global` and the other flags.
    pub fn flag_property(&self, name: &str) -> bool {
        let value = js_sys::Reflect::get(&self.0, &JsValue::from_str(name)).unwrap_or_default();
        value.as_bool().unwrap_or(false)
    }

    /// `regexp.lastIndex = value`
    pub fn set_last_index(&self, value: f64) {
        let _ = js_sys::Reflect::set(
            &self.0,
            &JsValue::from_str("lastIndex"),
            &JsValue::from_f64(value),
        );
    }

    /// `regexp.lastIndex`
    pub fn number_property(&self, name: &str) -> f64 {
        let value = js_sys::Reflect::get(&self.0, &JsValue::from_str(name)).unwrap_or_default();
        value.as_f64().unwrap_or(0.0)
    }

    pub fn test(&self, value: &Str) -> bool {
        call(&self.0, "test", &[str_to_js(value).into()])
            .as_bool()
            .unwrap_or(false)
    }
}

/// `text.replace(regexp, with)`
pub fn replace_regexp(value: &Str, regexp: &RegExp, with: &Str) -> Str {
    let args = [(*regexp.0).clone(), str_to_js(with).into()];
    text(&call(&str_to_js(value), "replace", &args))
}

/// `text.replace(regexp, f)`. (JS also passes the groups and the position to
/// `f`; only the match is given here.)
pub fn replace_regexp_with<F: Fn(Str) -> Str + ?Sized + 'static>(
    value: &Str,
    regexp: &RegExp,
    with: &Rc<F>,
) -> Str {
    replaced_with("replace", value, regexp, with)
}

/// `text.replaceAll(regexp, f)`
pub fn replace_all_regexp_with<F: Fn(Str) -> Str + ?Sized + 'static>(
    value: &Str,
    regexp: &RegExp,
    with: &Rc<F>,
) -> Str {
    replaced_with("replaceAll", value, regexp, with)
}

fn replaced_with<F: Fn(Str) -> Str + ?Sized + 'static>(
    name: &str,
    value: &Str,
    regexp: &RegExp,
    with: &Rc<F>,
) -> Str {
    // A `Closure` is a Rust closure that JavaScript can call. It must not
    // borrow, so it holds its own handle (`Rc`) to the function.
    let with = Rc::clone(with);
    let closure = Closure::<dyn Fn(js_sys::JsString) -> js_sys::JsString>::new(move |found| {
        str_to_js(&(*with)(str_from_js(found)))
    });
    let args = [(*regexp.0).clone(), closure.as_ref().clone()];
    text(&call(&str_to_js(value), name, &args))
}

/// `text.replaceAll(regexp, with)`
pub fn replace_all_regexp(value: &Str, regexp: &RegExp, with: &Str) -> Str {
    let args = [(*regexp.0).clone(), str_to_js(with).into()];
    text(&call(&str_to_js(value), "replaceAll", &args))
}

/// `text.split(regexp)`
pub fn split_regexp(value: &Str, regexp: &RegExp) -> Array<Str> {
    let parts = call(&str_to_js(value), "split", &[(*regexp.0).clone()]);
    let parts: js_sys::Array = parts.unchecked_into();
    Array::from_vec(parts.iter().map(|part| text(&part)).collect())
}

/// `text.match(regexp)`: the matches (with `g`) or the match and its groups. A
/// group that took no part is an empty text here; JS has `undefined` there.
pub fn match_regexp(value: &Str, regexp: &RegExp) -> Option<Array<Str>> {
    let found = call(&str_to_js(value), "match", &[(*regexp.0).clone()]);
    if found.is_null() {
        return None;
    }
    let found: js_sys::Array = found.unchecked_into();
    Some(Array::from_vec(
        found.iter().map(|part| text(&part)).collect(),
    ))
}

/// `regexp.exec(text)`: the next match and its groups, or `None`. With `g` or `y`
/// the regular expression remembers where it stopped (its `lastIndex`), as in JS.
/// A group that took no part is an empty text here; JS has `undefined` there.
pub fn exec_regexp(value: &Str, regexp: &RegExp) -> Option<Array<Str>> {
    let found = call(&regexp.0, "exec", &[str_to_js(value).into()]);
    if found.is_null() {
        return None;
    }
    Some(groups(found))
}

/// `text.matchAll(regexp)`: every match with its groups. JS needs the `g` flag, and
/// stops the program here, as a `TypeError` that nothing catches would.
pub fn match_all_regexp(value: &Str, regexp: &RegExp) -> Array<Array<Str>> {
    let found = call(&str_to_js(value), "matchAll", &[(*regexp.0).clone()]);
    let all = js_sys::Array::from(&found);
    Array::from_vec(all.iter().map(groups).collect())
}

/// The texts of a match: the whole match, then each group.
fn groups(found: JsValue) -> Array<Str> {
    let found: js_sys::Array = found.unchecked_into();
    Array::from_vec(found.iter().map(|part| text(&part)).collect())
}

/// `text.search(regexp)`
pub fn search_regexp(value: &Str, regexp: &RegExp) -> i32 {
    let at = call(&str_to_js(value), "search", &[(*regexp.0).clone()]);
    at.as_f64().unwrap_or(-1.0) as i32
}
