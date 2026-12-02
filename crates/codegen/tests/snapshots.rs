//! Compares generated Rust with the expected files in `tests/snapshots/`.
//!
//! After an intended change, rewrite them and review the diff:
//! `UPDATE_SNAPSHOTS=1 cargo test`

use std::env;
use std::fs;
use std::path::Path;

/// The Rust for `source`, which is relative to the repository root.
fn generated(source: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let source_path = root.join(source);
    let read = |path: &str| {
        let text = fs::read_to_string(path).map_err(|error| error.to_string())?;
        // An import may lead back to a file by a path written another way.
        let real = fs::canonicalize(path).map_err(|error| error.to_string())?;
        Ok(tsrs_frontend::Found {
            id: real.to_string_lossy().into_owned(),
            text,
        })
    };
    let entry = source_path.to_str().unwrap();
    let parsed = tsrs_frontend::parse_files(entry, read)
        .unwrap_or_else(|failure| panic!("{}", failure.render()))
        .program;
    let program = tsrs_checker::check(&parsed).unwrap_or_else(|errors| panic!("{errors:?}"));
    tsrs_codegen::generate(&program).rust
}

/// `source` is relative to the repository root.
fn check(source: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let file_name = Path::new(source).file_name().unwrap().to_str().unwrap();
    let actual = generated(source);
    let snapshot_path = root
        .join("tests/snapshots")
        .join(file_name)
        .with_extension("rs");
    if env::var_os("UPDATE_SNAPSHOTS").is_some() {
        fs::write(&snapshot_path, &actual).unwrap();
        return;
    }
    let expected = fs::read_to_string(&snapshot_path).unwrap_or_default();
    assert_eq!(
        actual,
        expected,
        "generated Rust differs from {}\nrun `UPDATE_SNAPSHOTS=1 cargo test` to accept",
        snapshot_path.display()
    );
}

#[test]
fn global_narrowing() {
    check("tests/run/global_narrowing.ts");
}

#[test]
fn enums() {
    check("tests/run/enums.ts");
}

#[test]
fn throws() {
    let rust = generated("tests/run/throws.ts");
    check("tests/run/throws.ts");
    // A function that can throw returns a `Result`; one that cannot does not.
    assert!(
        rust.contains("fn check(n: i32) -> Result<i32, Error>"),
        "{rust}"
    );
    assert!(rust.contains("fn safe(n: i32) -> Str {"), "{rust}");
}

#[test]
fn weak_refs() {
    let rust = generated("tests/run/weak_refs.ts");
    check("tests/run/weak_refs.ts");
    // `Tree` can refer to itself through `children`, so it is registered. `Leaf` and
    // `Owner` only come back through a `WeakRef`, so they are not.
    assert!(rust.contains("Collect for Tree"), "{rust}");
    assert!(!rust.contains("Collect for Leaf"), "{rust}");
    assert!(!rust.contains("Collect for Owner"), "{rust}");
}

#[test]
fn lowercase_type_names_do_not_make_rustc_warn() {
    let rust = generated("tests/run/lowercase_types.ts");
    assert!(rust.contains("non_camel_case_types"), "{rust}");
}

#[test]
fn conditional() {
    check("tests/run/conditional.ts");
}

#[test]
fn math() {
    check("tests/run/math.ts");
}

#[test]
fn string_methods() {
    check("tests/run/string_methods.ts");
}

#[test]
fn console() {
    check("tests/run/console.ts");
}

#[test]
fn array_methods() {
    check("tests/run/array_methods.ts");
}

#[test]
fn numbers() {
    check("tests/run/numbers.ts");
}

#[test]
fn globals() {
    check("tests/run/globals.ts");
}

#[test]
fn operators() {
    check("tests/run/operators.ts");
}

#[test]
fn optional() {
    check("tests/run/optional.ts");
}

#[test]
fn maps() {
    check("tests/run/maps.ts");
}

#[test]
fn destructure() {
    check("tests/run/destructure.ts");
}

#[test]
fn sorting_words() {
    check("tests/run/sorting_words.ts");
}

#[test]
fn optional_properties() {
    check("tests/run/optional_properties.ts");
}

#[test]
fn direct_undefined() {
    check("tests/run/direct_undefined.ts");
}

#[test]
fn walking() {
    check("tests/run/walking.ts");
}

#[test]
fn throwing() {
    check("tests/run/throwing.ts");
}

#[test]
fn more_arrays() {
    check("tests/run/more_arrays.ts");
}

#[test]
fn defaults() {
    check("tests/run/defaults.ts");
}

#[test]
fn text_unions() {
    check("tests/run/text_unions.ts");
}

#[test]
fn spread() {
    check("tests/run/spread.ts");
}

#[test]
fn todo() {
    check("examples/todo.ts");
}

#[test]
fn counter() {
    check("examples/counter.ts");
}

#[test]
fn page() {
    check("tests/dom/page.ts");
}

#[test]
fn fib() {
    check("examples/fib.ts");
}

#[test]
fn semantics() {
    check("tests/run/semantics.ts");
}

#[test]
fn nullable() {
    check("tests/run/nullable.ts");
}

#[test]
fn overflow() {
    check("tests/run/overflow.ts");
}

#[test]
fn remainder() {
    check("tests/run/remainder.ts");
}

#[test]
fn objects() {
    check("tests/run/objects.ts");
}

#[test]
fn arrays() {
    check("tests/run/arrays.ts");
}

#[test]
fn strings() {
    check("tests/run/strings.ts");
}

#[test]
fn float_division() {
    check("tests/run/float_division.ts");
}

#[test]
fn integers() {
    check("tests/run/integers.ts");
}

#[test]
fn closures() {
    check("examples/closures.ts");
}

#[test]
fn unions() {
    check("examples/unions.ts");
}

#[test]
fn shapes() {
    check("examples/shapes.ts");
}

#[test]
fn empty_exports() {
    check("tests/run/empty_exports.ts");
}

#[test]
fn modules() {
    check("tests/run/modules.ts");
}

#[test]
fn same_names() {
    check("tests/run/same_names.ts");
}

#[test]
fn array_exports() {
    check("tests/run/array_exports.ts");
}

#[test]
fn loop_counters() {
    check("tests/run/loop_counters.ts");
}

#[test]
fn lent_items() {
    check("tests/run/lent_items.ts");
}

#[test]
fn counter_remainders() {
    check("tests/run/counter_remainders.ts");
}

#[test]
fn push_many() {
    check("tests/run/push_many.ts");
}

#[test]
fn records() {
    check("tests/run/records.ts");
}

#[test]
fn char_codes() {
    check("tests/run/char_codes.ts");
}

#[test]
fn array_from_length() {
    check("tests/run/array_from_length.ts");
}

#[test]
fn list_extremes() {
    check("tests/run/list_extremes.ts");
}

#[test]
fn rest_parameters() {
    check("tests/run/rest_parameters.ts");
}

#[test]
fn literal_methods() {
    check("tests/run/literal_methods.ts");
}

#[test]
fn optional_calls() {
    check("tests/run/optional_calls.ts");
}

#[test]
fn assertions() {
    check("tests/run/assertions.ts");
}

#[test]
fn patterns() {
    check("tests/run/patterns.ts");
}

#[test]
fn or_values() {
    check("tests/run/or_values.ts");
}

#[test]
fn truthy() {
    check("tests/run/truthy.ts");
}

#[test]
fn callbacks() {
    check("tests/run/callbacks.ts");
}

#[test]
fn number_switch() {
    check("tests/run/number_switch.ts");
}

#[test]
fn accessors() {
    check("tests/run/accessors.ts");
}

#[test]
fn static_members() {
    check("tests/run/static_members.ts");
}

#[test]
fn param_patterns() {
    check("tests/run/param_patterns.ts");
}

#[test]
fn readonly_arrays() {
    check("tests/run/readonly_arrays.ts");
}

#[test]
fn const_functions() {
    check("tests/run/const_functions.ts");
}

#[test]
fn untyped() {
    check("tests/run/untyped.ts");
}

#[test]
fn read_once() {
    check("tests/run/read_once.ts");
}
