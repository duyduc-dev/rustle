//! Programs whose Wasm must agree with plain JS in Node: the middle ones.

use super::compare;
use super::compare_with_js;

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn rest_parameters_match_js() {
    compare_with_js(
        "tests/run/rest_parameters.ts",
        "tests/run/rest_parameters.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn method_syntax_matches_js() {
    compare_with_js(
        "tests/run/literal_methods.ts",
        "tests/run/literal_methods.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn optional_calls_match_js() {
    compare_with_js(
        "tests/run/optional_calls.ts",
        "tests/run/optional_calls.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn assertions_match_js() {
    compare_with_js("tests/run/assertions.ts", "tests/run/assertions.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn array_and_default_patterns_match_js() {
    compare_with_js("tests/run/patterns.ts", "tests/run/patterns.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn or_values_match_js() {
    compare_with_js("tests/run/or_values.ts", "tests/run/or_values.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn conditions_of_any_type_match_js() {
    compare_with_js("tests/run/truthy.ts", "tests/run/truthy.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn callbacks_without_types_match_js() {
    compare_with_js("tests/run/callbacks.ts", "tests/run/callbacks.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn number_switch_matches_js() {
    compare_with_js(
        "tests/run/number_switch.ts",
        "tests/run/number_switch.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn accessors_match_js() {
    compare_with_js("tests/run/accessors.ts", "tests/run/accessors.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn static_members_match_js() {
    compare_with_js(
        "tests/run/static_members.ts",
        "tests/run/static_members.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn destructured_parameters_match_js() {
    compare_with_js(
        "tests/run/param_patterns.ts",
        "tests/run/param_patterns.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn readonly_arrays_match_js() {
    compare_with_js(
        "tests/run/readonly_arrays.ts",
        "tests/run/readonly_arrays.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn const_functions_match_js() {
    compare_with_js(
        "tests/run/const_functions.ts",
        "tests/run/const_functions.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn loop_counters_match_js() {
    compare_with_js(
        "tests/run/loop_counters.ts",
        "tests/run/loop_counters.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn semantics_match_js() {
    compare_with_js("tests/run/semantics.ts", "tests/run/semantics.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn nullable_matches_js_or_stops() {
    compare_with_js("tests/run/nullable.ts", "tests/run/nullable.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn endless_recursion_never_breaks_the_module() {
    compare_with_js("tests/run/overflow.ts", "tests/run/overflow.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn tagged_unions_match_js() {
    compare_with_js("tests/run/tagged.ts", "tests/run/tagged.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn unions_match_js_or_stop() {
    compare_with_js("tests/run/unions.ts", "tests/run/unions.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn closures_match_js_or_stop() {
    compare_with_js("tests/run/closures.ts", "tests/run/closures.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn remainder_matches_js() {
    compare_with_js("tests/run/remainder.ts", "tests/run/remainder.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn objects_match_js_or_stop() {
    compare_with_js("tests/run/objects.ts", "tests/run/objects.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn arrays_match_js_or_stop() {
    compare_with_js("tests/run/arrays.ts", "tests/run/arrays.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn strings_match_js_or_stop() {
    compare_with_js("tests/run/strings.ts", "tests/run/strings.cases.json");
}

/// A quick build is compiled differently, so the cases that depend on how the
/// code is compiled are run on it as well.
#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn quick_builds_match_js() {
    let programs = [
        "overflow",
        "float_division",
        "integers",
        "semantics",
        "math",
        // The same bits as V8, also in a quick build.
        "math_exact",
        "operators",
        "maps",
        // `-0` and `NaN` as conditions.
        "truthy",
        // `match` on a `f64`.
        "number_switch",
        // The sign of a zero remainder.
        "counter_remainders",
        // Whether the program keeps an array is told by counting its handles.
        "array_exports",
    ];
    // A thread for each, like running promises side by side. The scope waits for
    // all of them, and fails if one does.
    std::thread::scope(|scope| {
        for name in programs {
            scope.spawn(move || {
                compare(
                    &format!("tests/run/{name}.ts"),
                    &format!("tests/run/{name}.cases.json"),
                    &["--quick"],
                );
            });
        }
    });
}
