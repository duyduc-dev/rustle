//! Programs whose Wasm must agree with plain JS in Node: the first ones.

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
