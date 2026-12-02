//! A check narrows a top-level `let` until something could change it.

use super::errors;
use super::expect_accepted;

const SETUP: &str = "
interface Item { id: i32; }
let current: Item | null = null;
let count: i32 | null = null;
let items: Item[] = [];
function reset(): void { current = null; }
function ready(): boolean { return current !== null; }
";

fn source(body: &str) -> String {
    format!("{SETUP}\nfunction f(n: i32): i32 {{ {body} return 0; }}")
}

#[test]
fn a_check_narrows_a_global_until_a_call() {
    expect_accepted(&source(
        "if (current !== null) { return current.id; } \
         if (count === null) { return 0; } return count + 1;",
    ));
    expect_accepted(&source(
        "if (current === null) { return 1; } const a: i32 = current.id; reset(); return a;",
    ));
    // The check and the use are not separated by a call.
    expect_accepted(&source(
        "if (current !== null && current.id > n) { return current.id; }",
    ));
    // An assignment says what it holds.
    expect_accepted(&source("current = { id: n }; return current.id;"));
    expect_accepted(&source("count = n; return count + 1;"));
    // Calls that cannot run code of the program change nothing.
    expect_accepted(&source(
        "if (current !== null) { console.log(n); const m: i32 = Math.abs(n); return current.id + m; }",
    ));
}

#[test]
fn a_call_that_may_change_a_global_forgets_the_check() {
    let null = "`current` may be `null`";
    for body in [
        // A call between the check and the use.
        "if (current !== null) { reset(); return current.id; }",
        // A call inside the condition, after the check.
        "if (current !== null && ready()) { return current.id; }",
        "if (ready() && current !== null) { reset(); return current.id; }",
        // A function the program has, held as a value, and a callback.
        "if (current !== null) { items.forEach((item: Item): void => { reset(); }); return current.id; }",
        // The use comes first in the next turn of a loop.
        "if (current !== null) { for (let i = 0; i < 2; i++) { n += current.id; reset(); } }",
        "if (current !== null) { while (n > 0) { n -= current.id; reset(); } }",
        // After an assignment of `null`.
        "current = null; return current.id;",
        // After the branches, where one of them called.
        "if (current !== null) { if (n > 0) { reset(); } return current.id; }",
    ] {
        let found: Vec<String> = errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(found, [null], "{body}");
    }
}
