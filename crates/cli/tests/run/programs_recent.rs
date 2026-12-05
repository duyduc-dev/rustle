//! Programs whose Wasm must agree with plain JS in Node: the newest ones.

use super::{build, compare_with_js, run};
use std::process::Command;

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

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn text_narrowing_matches_js() {
    compare_with_js(
        "tests/run/text_narrowing.ts",
        "tests/run/text_narrowing.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn untyped_fields_match_js() {
    compare_with_js(
        "tests/run/untyped_fields.ts",
        "tests/run/untyped_fields.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn union_assertions_match_js_or_stop() {
    compare_with_js(
        "tests/run/union_assertions.ts",
        "tests/run/union_assertions.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn lookups_match_js() {
    compare_with_js("tests/run/lookup.ts", "tests/run/lookup.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn errors_thrown_in_methods_match_js() {
    compare_with_js(
        "tests/run/method_throws.ts",
        "tests/run/method_throws.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn parameter_properties_match_js() {
    compare_with_js(
        "tests/run/param_properties.ts",
        "tests/run/param_properties.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn map_entries_match_js() {
    compare_with_js(
        "tests/run/map_entries.ts",
        "tests/run/map_entries.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn finally_matches_js() {
    compare_with_js("tests/run/finally.ts", "tests/run/finally.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn constructor_errors_match_js() {
    compare_with_js(
        "tests/run/constructor_throws.ts",
        "tests/run/constructor_throws.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn errors_reach_the_js_caller() {
    compare_with_js(
        "tests/run/export_throws.ts",
        "tests/run/export_throws.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn for_in_matches_js() {
    compare_with_js("tests/run/for_in.ts", "tests/run/for_in.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn tuples_match_js() {
    compare_with_js("tests/run/tuples.ts", "tests/run/tuples.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn generics_match_js() {
    compare_with_js("tests/run/generics.ts", "tests/run/generics.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn generic_classes_match_js() {
    compare_with_js(
        "tests/run/generic_classes.ts",
        "tests/run/generic_classes.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn implements_match_js() {
    compare_with_js("tests/run/implements.ts", "tests/run/implements.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn implements_more_match_js() {
    compare_with_js(
        "tests/run/implements_more.ts",
        "tests/run/implements_more.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn interface_extends_match_js() {
    compare_with_js(
        "tests/run/interface_extends.ts",
        "tests/run/interface_extends.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn class_extends_match_js() {
    compare_with_js(
        "tests/run/class_extends.ts",
        "tests/run/class_extends.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn class_extends_more_match_js() {
    compare_with_js(
        "tests/run/class_extends_more.ts",
        "tests/run/class_extends_more.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn json_stringify_match_js() {
    compare_with_js(
        "tests/run/json_stringify.ts",
        "tests/run/json_stringify.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn json_parse_match_js() {
    compare_with_js("tests/run/json_parse.ts", "tests/run/json_parse.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn json_parse_errors_match_js() {
    compare_with_js(
        "tests/run/json_parse_errors.ts",
        "tests/run/json_parse_errors.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn regexp_match_js() {
    compare_with_js("tests/run/regexp.ts", "tests/run/regexp.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn dates_match_js() {
    compare_with_js("tests/run/dates.ts", "tests/run/dates.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn enums_across_files_match_js() {
    compare_with_js(
        "tests/run/enum_modules.ts",
        "tests/run/enum_modules.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn abstract_classes_match_js() {
    compare_with_js(
        "tests/run/abstract_classes.ts",
        "tests/run/abstract_classes.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn instance_of_matches_js() {
    compare_with_js(
        "tests/run/instance_of.ts",
        "tests/run/instance_of.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn date_setters_match_js() {
    compare_with_js(
        "tests/run/date_setters.ts",
        "tests/run/date_setters.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn date_parts_match_js() {
    compare_with_js("tests/run/date_parts.ts", "tests/run/date_parts.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn date_statics_match_js() {
    compare_with_js(
        "tests/run/date_statics.ts",
        "tests/run/date_statics.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn abstract_properties_match_js() {
    compare_with_js(
        "tests/run/abstract_properties.ts",
        "tests/run/abstract_properties.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn json_parse_unions_match_js() {
    compare_with_js(
        "tests/run/json_parse_unions.ts",
        "tests/run/json_parse_unions.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn generic_new_matches_js() {
    compare_with_js(
        "tests/run/generic_new.ts",
        "tests/run/generic_new.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn generic_methods_match_js() {
    compare_with_js(
        "tests/run/generic_methods.ts",
        "tests/run/generic_methods.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn generic_bounds_match_js() {
    compare_with_js(
        "tests/run/generic_bounds.ts",
        "tests/run/generic_bounds.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn generic_aliases_match_js() {
    compare_with_js(
        "tests/run/generic_aliases.ts",
        "tests/run/generic_aliases.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn generic_unions_match_js() {
    compare_with_js(
        "tests/run/generic_unions.ts",
        "tests/run/generic_unions.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn accessor_throws_match_js() {
    compare_with_js(
        "tests/run/accessor_throws.ts",
        "tests/run/accessor_throws.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn json_parse_closed_matches_js() {
    compare_with_js(
        "tests/run/json_parse_closed.ts",
        "tests/run/json_parse_closed.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn dates_text_match_js() {
    compare_with_js("tests/run/dates_text.ts", "tests/run/dates_text.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn dates_print_match_js() {
    compare_with_js(
        "tests/run/dates_print.ts",
        "tests/run/dates_print.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn dates_identity_match_js() {
    compare_with_js(
        "tests/run/dates_identity.ts",
        "tests/run/dates_identity.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn nothing_both_match_js() {
    compare_with_js(
        "tests/run/nothing_both.ts",
        "tests/run/nothing_both.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn optional_nullable_match_js() {
    compare_with_js(
        "tests/run/optional_nullable.ts",
        "tests/run/optional_nullable.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn generic_type_bounds_match_js() {
    compare_with_js(
        "tests/run/generic_type_bounds.ts",
        "tests/run/generic_type_bounds.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn loose_null_matches_js() {
    compare_with_js("tests/run/loose_null.ts", "tests/run/loose_null.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn needs_runtime_clock_match_js() {
    compare_with_js(
        "tests/run/needs_clock.ts",
        "tests/run/needs_clock.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn needs_runtime_range_match_js() {
    compare_with_js(
        "tests/run/needs_range.ts",
        "tests/run/needs_range.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn update_expressions_match_js() {
    compare_with_js(
        "tests/run/update_expressions.ts",
        "tests/run/update_expressions.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn inline_types_match_js() {
    compare_with_js(
        "tests/run/inline_types.ts",
        "tests/run/inline_types.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn sort_default_matches_js() {
    compare_with_js(
        "tests/run/sort_default.ts",
        "tests/run/sort_default.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn error_classes_match_js() {
    compare_with_js(
        "tests/run/error_classes.ts",
        "tests/run/error_classes.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn number_value_matches_js() {
    compare_with_js(
        "tests/run/number_value.ts",
        "tests/run/number_value.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn unary_plus_matches_js() {
    compare_with_js("tests/run/unary_plus.ts", "tests/run/unary_plus.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn regexp_exec_matches_js() {
    compare_with_js(
        "tests/run/regexp_exec.ts",
        "tests/run/regexp_exec.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn swap_assignment_matches_js() {
    compare_with_js(
        "tests/run/swap_assignment.ts",
        "tests/run/swap_assignment.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn as_const_arrays_match_js() {
    compare_with_js(
        "tests/run/as_const_arrays.ts",
        "tests/run/as_const_arrays.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn satisfies_matches_js() {
    compare_with_js("tests/run/satisfies.ts", "tests/run/satisfies.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn utility_types_match_js() {
    compare_with_js(
        "tests/run/utility_types.ts",
        "tests/run/utility_types.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn number_radix_matches_js() {
    compare_with_js(
        "tests/run/number_radix.ts",
        "tests/run/number_radix.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn number_precision_matches_js() {
    compare_with_js(
        "tests/run/number_precision.ts",
        "tests/run/number_precision.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn array_fill_matches_js() {
    compare_with_js("tests/run/array_fill.ts", "tests/run/array_fill.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn code_point_at_matches_js() {
    compare_with_js(
        "tests/run/code_point_at.ts",
        "tests/run/code_point_at.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn object_assign_matches_js() {
    compare_with_js(
        "tests/run/object_assign.ts",
        "tests/run/object_assign.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn in_narrowing_matches_js() {
    compare_with_js(
        "tests/run/in_narrowing.ts",
        "tests/run/in_narrowing.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn keyof_matches_js() {
    compare_with_js("tests/run/keyof.ts", "tests/run/keyof.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn labels_match_js() {
    compare_with_js("tests/run/labels.ts", "tests/run/labels.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn comma_matches_js() {
    compare_with_js("tests/run/comma.ts", "tests/run/comma.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn for_in_array_matches_js() {
    compare_with_js(
        "tests/run/for_in_array.ts",
        "tests/run/for_in_array.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn static_blocks_match_js() {
    compare_with_js(
        "tests/run/static_blocks.ts",
        "tests/run/static_blocks.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn structured_clone_matches_js() {
    compare_with_js(
        "tests/run/structured_clone.ts",
        "tests/run/structured_clone.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn call_signatures_match_js() {
    compare_with_js(
        "tests/run/call_signatures.ts",
        "tests/run/call_signatures.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn arrow_effects_match_js() {
    compare_with_js(
        "tests/run/arrow_effects.ts",
        "tests/run/arrow_effects.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn default_inferred_matches_js() {
    compare_with_js(
        "tests/run/default_inferred.ts",
        "tests/run/default_inferred.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn split_limit_matches_js() {
    compare_with_js(
        "tests/run/split_limit.ts",
        "tests/run/split_limit.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn static_accessors_match_js() {
    compare_with_js(
        "tests/run/static_accessors.ts",
        "tests/run/static_accessors.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn index_signature_matches_js() {
    compare_with_js(
        "tests/run/index_signature.ts",
        "tests/run/index_signature.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn private_names_match_js() {
    compare_with_js(
        "tests/run/private_names.ts",
        "tests/run/private_names.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn generic_implements_matches_js() {
    compare_with_js(
        "tests/run/generic_implements.ts",
        "tests/run/generic_implements.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn to_string_method_matches_js() {
    compare_with_js(
        "tests/run/to_string_method.ts",
        "tests/run/to_string_method.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn fill_isarray_matches_js() {
    compare_with_js(
        "tests/run/fill_isarray.ts",
        "tests/run/fill_isarray.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn number_locale_matches_js() {
    compare_with_js(
        "tests/run/number_locale.ts",
        "tests/run/number_locale.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn reduce_first_matches_js() {
    compare_with_js(
        "tests/run/reduce_first.ts",
        "tests/run/reduce_first.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn callback_array_matches_js() {
    compare_with_js(
        "tests/run/callback_array.ts",
        "tests/run/callback_array.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn nan_infinity_matches_js() {
    compare_with_js(
        "tests/run/nan_infinity.ts",
        "tests/run/nan_infinity.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn map_pairs_matches_js() {
    compare_with_js("tests/run/map_pairs.ts", "tests/run/map_pairs.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn generic_keys_matches_js() {
    compare_with_js(
        "tests/run/generic_keys.ts",
        "tests/run/generic_keys.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn base_accessors_matches_js() {
    compare_with_js(
        "tests/run/base_accessors.ts",
        "tests/run/base_accessors.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn function_identity_matches_js() {
    compare_with_js(
        "tests/run/function_identity.ts",
        "tests/run/function_identity.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn nullish_assign_matches_js() {
    compare_with_js(
        "tests/run/nullish_assign.ts",
        "tests/run/nullish_assign.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn first_key_matches_js() {
    compare_with_js("tests/run/first_key.ts", "tests/run/first_key.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn substr_matches_js() {
    compare_with_js("tests/run/substr.ts", "tests/run/substr.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn set_views_matches_js() {
    compare_with_js("tests/run/set_views.ts", "tests/run/set_views.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn generic_defaults_matches_js() {
    compare_with_js(
        "tests/run/generic_defaults.ts",
        "tests/run/generic_defaults.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn from_entries_matches_js() {
    compare_with_js(
        "tests/run/from_entries.ts",
        "tests/run/from_entries.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn tuple_spread_matches_js() {
    compare_with_js(
        "tests/run/tuple_spread.ts",
        "tests/run/tuple_spread.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn never_fn_matches_js() {
    compare_with_js("tests/run/never_fn.ts", "tests/run/never_fn.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn to_sorted_matches_js() {
    compare_with_js("tests/run/to_sorted.ts", "tests/run/to_sorted.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn computed_keys_matches_js() {
    compare_with_js(
        "tests/run/computed_keys.ts",
        "tests/run/computed_keys.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn nested_destructuring_matches_js() {
    compare_with_js(
        "tests/run/nested_destructuring.ts",
        "tests/run/nested_destructuring.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn number_literals_matches_js() {
    compare_with_js(
        "tests/run/number_literals.ts",
        "tests/run/number_literals.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn intersection_matches_js() {
    compare_with_js(
        "tests/run/intersection.ts",
        "tests/run/intersection.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn nested_functions_matches_js() {
    compare_with_js(
        "tests/run/nested_functions.ts",
        "tests/run/nested_functions.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn array_of_void_matches_js() {
    compare_with_js(
        "tests/run/array_of_void.ts",
        "tests/run/array_of_void.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn list_with_matches_js() {
    compare_with_js("tests/run/list_with.ts", "tests/run/list_with.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn static_values_match_js() {
    compare_with_js(
        "tests/run/static_values.ts",
        "tests/run/static_values.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn local_leak_matches_js() {
    compare_with_js("tests/run/local_leak.ts", "tests/run/local_leak.cases.json");
}

/// A local function that is only called does not keep what it captures alive.
#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn local_functions_are_freed() {
    let (root, name, work_dir) = super::build("tests/run/local_leak.ts", &[]);
    for function in ["sumTo", "sumArrow"] {
        super::run(
            std::process::Command::new("node")
                .arg(root.join("tests/run/leaks_calls.mjs"))
                .arg(work_dir.join("build").join(&name).join("pkg"))
                .arg(&name)
                .arg(function)
                .arg("3")
                .arg("20000")
                .arg("2"),
        );
    }
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn local_enum_matches_js() {
    compare_with_js("tests/run/local_enum.ts", "tests/run/local_enum.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn type_predicates_match_js() {
    compare_with_js(
        "tests/run/type_predicates.ts",
        "tests/run/type_predicates.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn tag_names_match_js() {
    compare_with_js("tests/run/tag_names.ts", "tests/run/tag_names.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn bool_tags_match_js() {
    compare_with_js("tests/run/bool_tags.ts", "tests/run/bool_tags.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn rust_names_match_js() {
    compare_with_js("tests/run/rust_names.ts", "tests/run/rust_names.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn anonymous_objects_match_js() {
    compare_with_js(
        "tests/run/anonymous_objects.ts",
        "tests/run/anonymous_objects.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn math_spread_matches_js() {
    compare_with_js(
        "tests/run/math_spread.ts",
        "tests/run/math_spread.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn array_text_matches_js() {
    compare_with_js("tests/run/array_text.ts", "tests/run/array_text.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn regexp_replace_fn_matches_js() {
    compare_with_js(
        "tests/run/regexp_replace_fn.ts",
        "tests/run/regexp_replace_fn.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn switch_true_matches_js() {
    compare_with_js(
        "tests/run/switch_true.ts",
        "tests/run/switch_true.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn enum_includes_matches_js() {
    compare_with_js(
        "tests/run/enum_includes.ts",
        "tests/run/enum_includes.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn const_tuple_matches_js() {
    compare_with_js(
        "tests/run/const_tuple.ts",
        "tests/run/const_tuple.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn nullable_text_matches_js() {
    compare_with_js(
        "tests/run/nullable_text.ts",
        "tests/run/nullable_text.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn generic_arrows_match_js() {
    compare_with_js(
        "tests/run/generic_arrows.ts",
        "tests/run/generic_arrows.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn this_type_matches_js() {
    compare_with_js("tests/run/this_type.ts", "tests/run/this_type.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn math_more_matches_js() {
    compare_with_js("tests/run/math_more.ts", "tests/run/math_more.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn record_own_matches_js() {
    compare_with_js("tests/run/record_own.ts", "tests/run/record_own.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn object_entries_match_js() {
    compare_with_js(
        "tests/run/object_entries.ts",
        "tests/run/object_entries.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn array_length_set_matches_js() {
    compare_with_js(
        "tests/run/array_length_set.ts",
        "tests/run/array_length_set.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn uri_functions_match_js() {
    compare_with_js(
        "tests/run/uri_functions.ts",
        "tests/run/uri_functions.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn more_errors_match_js() {
    compare_with_js(
        "tests/run/more_errors.ts",
        "tests/run/more_errors.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn set_algebra_matches_js() {
    compare_with_js(
        "tests/run/set_algebra.ts",
        "tests/run/set_algebra.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn regexp_properties_match_js() {
    compare_with_js(
        "tests/run/regexp_properties.ts",
        "tests/run/regexp_properties.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn array_views_match_js() {
    compare_with_js(
        "tests/run/array_views.ts",
        "tests/run/array_views.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn or_assign_matches_js() {
    compare_with_js("tests/run/or_assign.ts", "tests/run/or_assign.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn const_object_matches_js() {
    compare_with_js(
        "tests/run/const_object.ts",
        "tests/run/const_object.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn object_freeze_matches_js() {
    compare_with_js(
        "tests/run/object_freeze.ts",
        "tests/run/object_freeze.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn generic_inline_matches_js() {
    compare_with_js(
        "tests/run/generic_inline.ts",
        "tests/run/generic_inline.cases.json",
    );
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
fn zero_param_callbacks_match_js() {
    compare_with_js(
        "tests/run/zero_param_callbacks.ts",
        "tests/run/zero_param_callbacks.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn for_in_record_values_match_js() {
    compare_with_js(
        "tests/run/for_in_record_values.ts",
        "tests/run/for_in_record_values.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn generic_arrow_result_matches_js() {
    compare_with_js(
        "tests/run/generic_arrow_result.ts",
        "tests/run/generic_arrow_result.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn enum_object_matches_js() {
    compare_with_js(
        "tests/run/enum_object.ts",
        "tests/run/enum_object.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn enum_switch_exhaustive_matches_js() {
    compare_with_js(
        "tests/run/enum_switch_exhaustive.ts",
        "tests/run/enum_switch_exhaustive.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn readonly_tuple_matches_js() {
    compare_with_js(
        "tests/run/readonly_tuple.ts",
        "tests/run/readonly_tuple.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn generic_base_interface_matches_js() {
    compare_with_js(
        "tests/run/generic_base_interface.ts",
        "tests/run/generic_base_interface.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn kind_text_field_matches_js() {
    compare_with_js(
        "tests/run/kind_text_field.ts",
        "tests/run/kind_text_field.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn switch_on_value_matches_js() {
    compare_with_js(
        "tests/run/switch_on_value.ts",
        "tests/run/switch_on_value.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn generic_rest_matches_js() {
    compare_with_js(
        "tests/run/generic_rest.ts",
        "tests/run/generic_rest.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn never_param_matches_js() {
    compare_with_js(
        "tests/run/never_param.ts",
        "tests/run/never_param.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn rest_after_default_matches_js() {
    compare_with_js(
        "tests/run/rest_after_default.ts",
        "tests/run/rest_after_default.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn flat_depth_matches_js() {
    compare_with_js("tests/run/flat_depth.ts", "tests/run/flat_depth.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn enum_literal_name_matches_js() {
    compare_with_js(
        "tests/run/enum_literal_name.ts",
        "tests/run/enum_literal_name.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn array_from_map_matches_js() {
    compare_with_js(
        "tests/run/array_from_map.ts",
        "tests/run/array_from_map.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn top_level_statements_match_js() {
    compare_with_js(
        "tests/run/top_level_statements.ts",
        "tests/run/top_level_statements.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn inferred_void_matches_js() {
    compare_with_js(
        "tests/run/inferred_void.ts",
        "tests/run/inferred_void.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn null_start_matches_js() {
    compare_with_js("tests/run/null_start.ts", "tests/run/null_start.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn null_only_matches_js() {
    compare_with_js("tests/run/null_only.ts", "tests/run/null_only.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn union_both_matches_js() {
    compare_with_js("tests/run/union_both.ts", "tests/run/union_both.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn top_destructure_matches_js() {
    compare_with_js(
        "tests/run/top_destructure.ts",
        "tests/run/top_destructure.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn exported_values_match_js() {
    let (root, name, work_dir) = build("tests/run/exported_values.ts", &[]);
    run(Command::new("node")
        .arg(root.join("tests/run/exported_values.mjs"))
        .arg(root.join("tests/run/exported_values.ts"))
        .arg(work_dir.join("build").join(&name).join("pkg")));
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn default_imports_match_js() {
    compare_with_js(
        "tests/run/default_import.ts",
        "tests/run/default_import.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn namespace_imports_match_js() {
    compare_with_js(
        "tests/run/namespace_import.ts",
        "tests/run/namespace_import.cases.json",
    );
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn export_lists_match_js() {
    compare_with_js(
        "tests/run/export_list.ts",
        "tests/run/export_list.cases.json",
    );
}
