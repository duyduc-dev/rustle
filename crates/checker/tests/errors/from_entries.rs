//! `Object.fromEntries(pairs)` and `new Map(pairs)` from a list of pairs.

use super::errors;
use super::expect_accepted;

#[test]
fn pairs_make_records_and_maps() {
    expect_accepted(
        "function f(p: [string, i32][]): i32 {\n\
         const r: Record<string, i32> = Object.fromEntries(p);\n\
         const m = new Map<string, i32>(p); return m.size + Object.keys(r).length; }",
    );
    for (body, expected) in [
        (
            "const r = Object.fromEntries([1, 2]);",
            "`Object.fromEntries` takes a list of `[string, value]` pairs, found `number[]`",
        ),
        (
            "const r = Object.fromEntries(p.map((x): [i32, i32] => [1, 2]));",
            "takes a list of `[string, value]` pairs",
        ),
        (
            "const m = new Map(p.map((x): i32 => 1));",
            "a `Map` starts from a list of `[key, value]` pairs",
        ),
    ] {
        let source = format!("function f(p: [string, i32][]): void {{ {body} }}");
        let found = errors(&source);
        assert_eq!(found.len(), 1, "{body}: {found:?}");
        assert!(found[0].message.contains(expected), "{body}: {found:?}");
    }
}
