//! The test page of a build.

use tsrs_checker::type_name;
use tsrs_checker::typed::{Function, Program, Type};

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
    // Names are checked to be ASCII letters, digits and `_`, so they need no
    // escaping inside these JS strings.
    let functions: Vec<String> = program
        .functions
        .iter()
        .filter(|function| function.exported && !starts(function))
        .map(|function| {
            let params: Vec<String> = function
                .params
                .iter()
                .map(|param| {
                    format!(
                        r#"{{ name: "{}", type: "{}" }}"#,
                        param.name,
                        type_name(&param.ty)
                    )
                })
                .collect();
            format!(
                r#"{{ name: "{}", params: [{}], returns: "{}" }}"#,
                function.name,
                params.join(", "),
                type_name(&function.return_type)
            )
        })
        .collect();

    PAGE_TEMPLATE
        .replace("__MODULE__", name)
        .replace("/*__RUNS_MAIN__*/false", &runs_main.to_string())
        .replace("/*__FUNCTIONS__*/", &functions.join(",\n        "))
}
