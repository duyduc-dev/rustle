//! The test page of a build.

use tsrs_checker::type_name;
use tsrs_checker::typed::{Function, Param, Program, Type};

// `include_str!` copies a file's text into the compiled program.
const PAGE_TEMPLATE: &str = include_str!("../page.html");

/// A page with one small form per exported function. A program that uses the DOM
/// and exports `main(): void` has `main` run when the page loads instead.
pub fn page(program: &Program, name: &str) -> String {
    let starts = |function: &&Function| {
        program.uses_dom
            && function.name == "main"
            && function.params.is_empty()
            && function.return_type == Type::Void
    };
    let runs_main = program.functions.iter().any(|f| f.exported && starts(&f));
    let functions: Vec<String> = program
        .functions
        .iter()
        .filter(|function| function.exported && !starts(function))
        .map(description)
        .collect();

    PAGE_TEMPLATE
        .replace("__MODULE__", name)
        .replace("/*__RUNS_MAIN__*/false", &runs_main.to_string())
        .replace("/*__FUNCTIONS__*/", &functions.join(",\n        "))
}

/// An export, as a JS object for the page's script.
fn description(function: &Function) -> String {
    let params: Vec<String> = function.params.iter().map(param).collect();
    format!(
        "{{ name: {}, params: [{}], returns: {} }}",
        text(&function.name),
        params.join(", "),
        text(&type_name(&function.return_type))
    )
}

/// What the page needs to know to ask for one argument: what to show, what kind
/// of value to pass, and what it may pass instead of one.
fn param(param: &Param) -> String {
    let (ty, empty) = match &param.ty {
        Type::Nullable(inner, nothing) => (&**inner, text(nothing.word())),
        other => (other, "null".to_string()),
    };
    // An array is typed in as its items, with commas between them.
    let (ty, list) = match ty {
        Type::Array(item, _) => (&**item, true),
        other => (other, false),
    };
    let kind = match ty {
        Type::Boolean => "boolean",
        Type::Number | Type::I32 => "number",
        _ => "string",
    };
    // A text union starts with one of its texts.
    let first = match ty {
        Type::Text(texts) => texts.first().map_or(String::new(), |first| first.clone()),
        _ if kind == "string" => "hello".to_string(),
        _ => "10".to_string(),
    };
    let first = match kind {
        "string" if list => "b, a".to_string(),
        "number" if list => "3, 1, 2".to_string(),
        "boolean" if list => "true, false".to_string(),
        _ => first,
    };
    format!(
        "{{ name: {}, type: {}, kind: {}, list: {list}, first: {}, empty: {empty} }}",
        text(&param.name),
        text(&type_name(&param.ty)),
        text(kind),
        text(&first)
    )
}

/// A JS string. Rust's `{:?}` escapes it the way JS reads it, and `<` is escaped
/// too, so that a text can never end the page's script.
fn text(value: &str) -> String {
    format!("{value:?}").replace('<', "\\u{3c}")
}
