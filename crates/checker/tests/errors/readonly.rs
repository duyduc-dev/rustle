//! `readonly` arrays.

use super::errors;
use super::expect_accepted;

fn source(body: &str) -> String {
    format!(
        "interface Crate {{ items: readonly i32[]; }} \
         function take(a: i32[]): void {{}} \
         function f(r: readonly i32[], a: i32[], n: number[], rows: readonly i32[][], \
         deep: (readonly i32[])[], crate: Crate, m: readonly i32[] | null): void {{ {body} }}"
    )
}

fn messages(body: &str) -> Vec<String> {
    errors(&source(body))
        .into_iter()
        .map(|error| error.message)
        .collect()
}

#[test]
fn nothing_changes_a_readonly_array() {
    for (body, method) in [
        ("r.push(1);", "push"),
        ("r.pop();", "pop"),
        ("r.shift();", "shift"),
        ("r.unshift(1);", "unshift"),
        ("r.sort((x: i32, y: i32): i32 => x - y);", "sort"),
        ("r.reverse();", "reverse"),
        ("r.splice(0);", "splice"),
        ("crate.items.push(1);", "push"),
        ("if (m !== null) { m.push(1); }", "push"),
        ("m?.push(1);", "push"),
        ("deep[0].push(1);", "push"),
        ("for (const row of deep) { row.reverse(); }", "reverse"),
    ] {
        let expected =
            format!("`{method}` changes the array, which a `readonly i32[]` does not allow");
        assert_eq!(messages(body), [expected], "{body}");
    }
    let item = "cannot assign to an item of a `readonly i32[]`";
    for body in [
        "r[0] = 1;",
        "r[0] += 1;",
        "r[0]++;",
        "crate.items[0] = 1;",
        "deep[0][0] = 1;",
    ] {
        assert_eq!(messages(body), [item], "{body}");
    }
    assert_eq!(
        messages("rows.push([1]);"),
        ["`push` changes the array, which a `readonly i32[][]` does not allow"]
    );
}

#[test]
fn a_readonly_array_does_not_become_a_changeable_one() {
    let message = "expected `i32[]`, found `readonly i32[]`";
    for body in [
        "const x: i32[] = r;",
        "take(r);",
        "a = r;",
        "const x: i32[] = crate.items;",
        "const x: i32[] = a.length > 0 ? r : a;",
        "const x: i32[][] = [r];",
    ] {
        assert_eq!(messages(body), [message], "{body}");
    }
    let help = errors(&source("take(r);"))[0].help.clone().unwrap();
    assert!(help.contains(".slice()"), "{help}");
    // The items must be the very same type, or one name could put into the array
    // what another does not expect.
    for body in [
        "const x: readonly number[] = a;",
        "const x: readonly (readonly i32[])[] = rows;",
        "const x: (readonly i32[])[] = [a]; const y: i32[][] = x;",
    ] {
        assert_eq!(messages(body).len(), 1, "{body}");
    }
}

#[test]
fn reading_a_readonly_array_is_free() {
    expect_accepted(&source(
        "const x: readonly i32[] = a; const y: readonly i32[] | null = a; const z: readonly i32[] = [1, 2]; \
         const same: i32[] = r.slice(); const more: i32[] = r.concat(a, r); more.push(1); \
         const mapped: i32[] = r.map((v: i32): i32 => v); mapped.push(1); \
         const kept: i32[] = r.filter((v: i32): boolean => true); kept.push(1); \
         const spread: i32[] = [...r]; spread.push(1); const from: i32[] = Array.from(r); from.push(1); \
         const flat: i32[] = deep.flat(); flat.push(1); \
         const both: i32[] = deep.flatMap((row: readonly i32[]): readonly i32[] => row); both.push(1); \
         a = a.concat(r); const s: Set<i32> = new Set<i32>(r); const t: string = r.join() + `${r.indexOf(1)}`; \
         for (const v of r) {} for (const [i, v] of r.entries()) {} \
         const either: readonly i32[] = a.length > 0 ? a : r; const other: readonly i32[] = m ?? a; \
         const inner: readonly (readonly i32[])[] = [a, r]; rows[0].push(1);",
    ));
}
