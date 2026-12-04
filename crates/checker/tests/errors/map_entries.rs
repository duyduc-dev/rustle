//! A map as a list of `[key, value]` pairs, and `NaN`.

use super::errors;
use super::expect_accepted;

#[test]
fn a_map_goes_through_its_pairs() {
    expect_accepted(
        "function f(m: Map<string, number>): number {\n\
         const a = [...m]; const b = Array.from(m.entries()); let t = a[0][1] + b.length;\n\
         for (const p of m) { t += p[1]; }\n\
         return t + NaN + Infinity; }",
    );
    let found = errors(
        "function f(m: Map<string, number>): string { return [...m][0][0] + [...m][0][1]; }",
    );
    assert_eq!(found.len(), 0, "{found:?}");
    // A set's entries are `[item, item]` pairs.
    let found = errors("function f(s: Set<number>): number { return s.entries().length; }");
    assert_eq!(found.len(), 0, "{found:?}");
    let found = errors("function f(s: Set<number>): number { return s.pairs().length; }");
    assert_eq!(found.len(), 1);
}
