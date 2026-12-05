//! Type errors that must be reported, and programs that must be accepted.

mod accessors;
mod anonymous_objects;
mod array_fill;
mod array_length_set;
mod array_text;
mod assertions;
mod base_accessors;
mod basics;
mod bool_tags;
mod callable_values;
mod callback_array;
mod callbacks;
mod closures;
mod collections;
mod collections_more;
mod computed_keys;
mod dates;
mod enums;
mod error_classes;
mod extends;
mod fill_isarray;
mod first_key;
mod for_in_present;
mod from_entries;
mod function_identity;
mod functions;
mod generic_aliases;
mod generic_bounds;
mod generic_implements;
mod generic_keys;
mod generic_methods;
mod generic_type_bounds;
mod generic_types;
mod generic_unions;
mod generics;
mod global_narrowing;
mod implements;
mod in_narrowing;
mod inference;
mod inheritance;
mod inline_types;
mod instance_of;
mod intersection;
mod json;
mod json_parse;
mod keyof;
mod list_with;
mod loose_null;
mod map_entries;
mod modules;
mod never_fn;
mod nullable;
mod nullish_assign;
mod number_literals;
mod number_locale;
mod number_switch;
mod object_unions;
mod objects;
mod operators;
mod or_values;
mod page;
mod page_more;
mod private_names;
mod readonly;
mod records;
mod reduce_first;
mod regexp;
mod regexp_properties;
mod set_algebra;
mod set_views;
mod strings_arrays;
mod strings_arrays_more;
mod structured_clone;
mod switch_on_property;
mod tag_names;
mod text_narrowing;
mod texts;
mod throws;
mod to_string_method;
mod truthy;
mod tuple_spread;
mod tuples;
mod undefined;
mod unions;
mod update_expressions;
mod utility_types;
mod weak_refs;

use tsrs_checker::check;
use tsrs_frontend::Diagnostic;
use tsrs_frontend::parse;

pub(crate) fn errors(source: &str) -> Vec<Diagnostic> {
    let program = parse("t.ts", source).unwrap_or_else(|error| panic!("{error}\n{source}"));
    match check(&program) {
        Ok(_) => Vec::new(),
        Err(errors) => errors,
    }
}

/// Wraps statements in a function that has one variable of each type, and
/// expects exactly one error with this message.
pub(crate) fn expect_error(body: &str, message: &str) {
    let source = format!(
        "function f(n: number, i: i32, b: boolean): void {{\n{body}\n}}\n\
         function two(a: number, c: i32): number {{ return a + c; }}\n\
         function log(): void {{}}"
    );
    let messages: Vec<String> = errors(&source).into_iter().map(|e| e.message).collect();
    assert_eq!(messages, [message], "source:\n{source}");
}

pub(crate) fn expect_accepted(source: &str) {
    assert_eq!(errors(source), [], "source:\n{source}");
}

pub(crate) const SHAPES: &str = "
interface Point { x: number; readonly id: i32; }
interface Other { x: number; id: i32; }
class Box1 {
  private secret: i32 = 0;
  readonly size: i32;
  done: boolean = false;
  constructor(size: i32) { this.size = size; }
  private hidden(): void {}
  log(): void {}
  peek(other: Box1): i32 { other.hidden(); return other.secret; }
}
";

pub(crate) fn expect_object_error(body: &str, message: &str) {
    let source = format!(
        "{SHAPES}function g(p: Point, o: Other, b: Box1, n: number, i: i32): void {{ {body} }}"
    );
    let found = errors(&source);
    let messages: Vec<&str> = found.iter().map(|e| e.message.as_str()).collect();
    assert_eq!(messages, [message], "{body}");
}

/// Every message for one class.
pub(crate) fn class_errors(body: &str) -> Vec<String> {
    let source = format!("class C {{ {body} }}\nfunction take(c: C): void {{}}");
    errors(&source).into_iter().map(|e| e.message).collect()
}

pub(crate) const NULLABLE: &str = "
interface Node { value: i32; next: Node | null; }
class Counter { count: i32 = 0; bump(): void {} }
function maybe(): Node | null { return null; }
";

/// Statements in a function with a nullable variable of each kind.
pub(crate) fn nullable_source(body: &str) -> String {
    format!(
        "{NULLABLE}function g(a: Node | null, b: Node | null, n: number | null, i: i32 | null, \
         s: string | null, list: i32[] | null, c: Counter | null, x: number, q: boolean): void \
         {{ {body} }}"
    )
}

pub(crate) fn expect_null_error(body: &str, message: &str) {
    let found = errors(&nullable_source(body));
    let messages: Vec<&str> = found.iter().map(|e| e.message.as_str()).collect();
    assert_eq!(messages, [message], "{body}");
}

/// Wraps statements in a function with a few things closures work on.
pub(crate) fn closure_source(body: &str) -> String {
    format!(
        "class C {{ n: i32; run: () => void; \
           constructor() {{ this.n = 0; this.run = (): void => {{}}; }} m(): void {{}} }}\n\
         function double(x: i32): i32 {{ return x * 2; }}\n\
         function f(n: number, k: i32, a: i32[], c: C): void {{\n{body}\n}}"
    )
}

/// Wraps statements in a function with a few union variables.
pub(crate) fn union_source(body: &str) -> String {
    format!(
        "interface P {{ v: number | string; }}\n\
         function f(u: number | string, v: number | string | boolean, w: number | string | null, \
         x: i32 | string, n: number, s: string, p: P): void {{\n{body}\n}}"
    )
}

/// Wraps statements in a function with a few object unions.
pub(crate) fn tagged_source(body: &str) -> String {
    format!(
        "interface C {{ kind: \"c\"; r: number; id: number; both: i32; }}\n\
         interface S {{ kind: \"s\"; side: number; id: string; both: i32; }}\n\
         interface T {{ kind: \"t\"; base: number; both: i32; }}\n\
         type Sh = C | S | T;\n\
         function f(a: Sh, b: Sh, c: C, m: Sh | null, n: number, k: i32, word: string): void {{\n\
         {body}\n}}"
    )
}

/// Wraps statements in a function that has an element, and expects exactly one
/// error with this message.
pub(crate) fn expect_page_error(body: &str, message: &str) {
    let source = format!(
        "function f(e: HTMLElement, m: HTMLElement | null, s: string): void {{\n{body}\n}}\n\
         function log(): void {{}}"
    );
    let messages: Vec<String> = errors(&source).into_iter().map(|e| e.message).collect();
    assert_eq!(messages, [message], "source:\n{source}");
}
