//! `WeakRef<T>`: a pointer that does not keep its target alive.

use super::errors;
use super::expect_accepted;

fn source(body: &str) -> String {
    format!(
        "interface Tree {{ id: i32; parent: WeakRef<Tree> | null; children: Tree[]; }}\n\
         function f(n: Tree, w: WeakRef<Tree>, i: i32, t: string, el: HTMLElement): void {{ {body} }}"
    )
}

#[test]
fn weak_refs_are_checked() {
    for (body, message) in [
        (
            "const x: Tree = w.deref();",
            "expected `Tree`, found `Tree | undefined`",
        ),
        (
            "const x = new WeakRef(i);",
            "a `WeakRef` holds an object or an element, found `i32`",
        ),
        (
            "w.get();",
            "method `get` is not supported on `WeakRef<Tree>`",
        ),
        ("w.deref(i);", "`deref` expects 0 arguments, found 1"),
        ("console.log(w);", "a `WeakRef` cannot be printed yet"),
        (
            "const y: i32 = n.parent.deref()?.id ?? 0;",
            "`n.parent` may be `null`",
        ),
        (
            "const same = w === w;",
            "cannot compare `WeakRef<Tree>` with `WeakRef<Tree>`",
        ),
    ] {
        let found: Vec<String> = errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(found, [message], "{body}");
    }
}

#[test]
fn weak_refs_are_accepted() {
    expect_accepted(&source(
        "const own: WeakRef<Tree> = new WeakRef(n); const same = new WeakRef<Tree>(n); \
         n.parent = new WeakRef(n); const back: Tree | undefined = w.deref(); \
         const link: WeakRef<Tree> | null = n.parent; if (link !== null) { const up: Tree | undefined = link.deref(); if (up !== undefined) { i = up.id; } } \
         const e = new WeakRef(el); const found: HTMLElement | undefined = e.deref(); \
         const held: WeakRef<HTMLElement>[] = [e]; i = w.deref()?.id ?? 0;",
    ));
}
