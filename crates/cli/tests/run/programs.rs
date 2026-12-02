//! Programs whose Wasm must agree with plain JS in Node.

use super::compare;
use super::compare_with_js;

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn programs_of_many_files_match_js_or_stop() {
    compare_with_js("tests/run/modules.ts", "tests/run/modules.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn files_with_the_same_names_match_js_or_stop() {
    compare_with_js("tests/run/same_names.ts", "tests/run/same_names.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn array_exports_match_js_or_stop() {
    compare_with_js(
        "tests/run/array_exports.ts",
        "tests/run/array_exports.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn variables_read_once_match_js() {
    compare_with_js("tests/run/read_once.ts", "tests/run/read_once.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn variables_without_types_match_js() {
    compare_with_js("tests/run/untyped.ts", "tests/run/untyped.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn lent_items_match_js() {
    compare_with_js("tests/run/lent_items.ts", "tests/run/lent_items.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn counter_remainders_match_js() {
    compare_with_js(
        "tests/run/counter_remainders.ts",
        "tests/run/counter_remainders.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn push_many_matches_js() {
    compare_with_js("tests/run/push_many.ts", "tests/run/push_many.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn cycles_match_js() {
    compare_with_js("tests/run/cycles.ts", "tests/run/cycles.cases.json");
}

/// Without the collector every 1,000 trees took another 25 MB.
#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn cycles_are_freed() {
    let (root, name, work_dir) = super::build("tests/run/cycles.ts", &[]);
    super::run(
        std::process::Command::new("node")
            .arg(root.join("tests/run/leaks.mjs"))
            .arg(work_dir.join("build").join(&name).join("pkg"))
            .arg(&name)
            .arg("2"),
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn cycles_through_maps_match_js() {
    compare_with_js(
        "tests/run/cycles_maps.ts",
        "tests/run/cycles_maps.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn cycles_through_maps_are_freed() {
    let (root, name, work_dir) = super::build("tests/run/cycles_maps.ts", &[]);
    super::run(
        std::process::Command::new("node")
            .arg(root.join("tests/run/leaks.mjs"))
            .arg(work_dir.join("build").join(&name).join("pkg"))
            .arg(&name)
            .arg("2"),
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn weak_refs_match_js() {
    compare_with_js("tests/run/weak_refs.ts", "tests/run/weak_refs.cases.json");
}

/// A back link made with `WeakRef` makes no cycle, so nothing leaks, with or without
/// the collector.
#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn weak_refs_leave_no_cycle() {
    let (root, name, work_dir) = super::build("tests/run/weak_refs.ts", &[]);
    super::run(
        std::process::Command::new("node")
            .arg(root.join("tests/run/leaks.mjs"))
            .arg(work_dir.join("build").join(&name).join("pkg"))
            .arg(&name)
            .arg("2"),
    );
}

/// A stop just short of the engine's limit on nested calls still gets its report.
/// The small stacks are where it was lost; the default is checked too.
#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn stops_near_the_call_limit_are_reported() {
    let (root, name, work_dir) = super::build("tests/run/stack_edge.ts", &[]);
    for stack in ["--stack-size=150", "--stack-size=300", "--stack-size=984"] {
        super::run(
            std::process::Command::new("node")
                .arg(stack)
                .arg(root.join("tests/run/stack_edge.mjs"))
                .arg(work_dir.join("build").join(&name).join("pkg")),
        );
    }
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn enums_match_js() {
    compare_with_js("tests/run/enums.ts", "tests/run/enums.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn throws_match_js() {
    compare_with_js("tests/run/throws.ts", "tests/run/throws.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn stop_state_matches_js() {
    compare_with_js("tests/run/stop_state.ts", "tests/run/stop_state.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn global_narrowing_matches_js() {
    compare_with_js(
        "tests/run/global_narrowing.ts",
        "tests/run/global_narrowing.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn math_exact_matches_js() {
    compare_with_js("tests/run/math_exact.ts", "tests/run/math_exact.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn lowercase_types_match_js() {
    compare_with_js(
        "tests/run/lowercase_types.ts",
        "tests/run/lowercase_types.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn sort_nan_matches_js() {
    compare_with_js("tests/run/sort_nan.ts", "tests/run/sort_nan.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn records_match_js() {
    compare_with_js("tests/run/records.ts", "tests/run/records.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn char_codes_match_js() {
    compare_with_js("tests/run/char_codes.ts", "tests/run/char_codes.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn array_from_length_matches_js() {
    compare_with_js(
        "tests/run/array_from_length.ts",
        "tests/run/array_from_length.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn list_extremes_match_js() {
    compare_with_js(
        "tests/run/list_extremes.ts",
        "tests/run/list_extremes.cases.json",
    );
}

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

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn conditionals_match_js() {
    compare_with_js(
        "tests/run/conditional.ts",
        "tests/run/conditional.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn math_matches_js() {
    compare_with_js("tests/run/math.ts", "tests/run/math.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn string_methods_match_js_or_stop() {
    compare_with_js(
        "tests/run/string_methods.ts",
        "tests/run/string_methods.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn console_log_prints_what_js_prints() {
    compare_with_js("tests/run/console.ts", "tests/run/console.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn array_methods_match_js_or_stop() {
    compare_with_js(
        "tests/run/array_methods.ts",
        "tests/run/array_methods.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn numbers_and_text_match_js_or_stop() {
    compare_with_js("tests/run/numbers.ts", "tests/run/numbers.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn top_level_variables_match_js() {
    compare_with_js("tests/run/globals.ts", "tests/run/globals.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn bit_operators_and_loops_match_js() {
    compare_with_js("tests/run/operators.ts", "tests/run/operators.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn optional_chains_match_js() {
    compare_with_js("tests/run/optional.ts", "tests/run/optional.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn maps_and_sets_match_js() {
    compare_with_js("tests/run/maps.ts", "tests/run/maps.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn destructuring_matches_js() {
    compare_with_js(
        "tests/run/destructure.ts",
        "tests/run/destructure.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn assigning_what_is_in_use_matches_js() {
    compare_with_js("tests/run/in_use.ts", "tests/run/in_use.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn sorting_words_matches_js() {
    compare_with_js(
        "tests/run/sorting_words.ts",
        "tests/run/sorting_words.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn optional_properties_match_js() {
    compare_with_js(
        "tests/run/optional_properties.ts",
        "tests/run/optional_properties.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn direct_undefined_matches_js() {
    compare_with_js(
        "tests/run/direct_undefined.ts",
        "tests/run/direct_undefined.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn walking_matches_js() {
    compare_with_js("tests/run/walking.ts", "tests/run/walking.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn throwing_stops() {
    compare_with_js("tests/run/throwing.ts", "tests/run/throwing.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn more_arrays_match_js() {
    compare_with_js(
        "tests/run/more_arrays.ts",
        "tests/run/more_arrays.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn defaults_match_js() {
    compare_with_js("tests/run/defaults.ts", "tests/run/defaults.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn text_unions_match_js() {
    compare_with_js(
        "tests/run/text_unions.ts",
        "tests/run/text_unions.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn spread_matches_js() {
    compare_with_js("tests/run/spread.ts", "tests/run/spread.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn float_division_matches_js() {
    compare_with_js(
        "tests/run/float_division.ts",
        "tests/run/float_division.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn integers_match_js_or_stop() {
    compare_with_js("tests/run/integers.ts", "tests/run/integers.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn fib_example_matches_js() {
    compare_with_js("examples/fib.ts", "tests/run/fib.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn empty_exports_match_js_or_stop() {
    compare_with_js(
        "tests/run/empty_exports.ts",
        "tests/run/empty_exports.cases.json",
    );
}
