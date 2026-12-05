//! An object type written inline that names a type parameter.

#[test]
fn an_inline_type_may_name_the_type_parameters_around_it() {
    for source in [
        "class Q<T> { private h: { p: number; v: T }[] = []; add(p: number, v: T): void { this.h.push({ p, v }); } }",
        "function pairs<A>(a: A[]): { i: number; item: A }[] { return a.map((item, i) => ({ i, item })); }",
        "interface Box<T> { entries: { key: string; value: T }[] }",
        "class Two<K, V> { e: { k: K; v: V }[] = []; only: { v: V }[] = []; plain: { n: number }[] = []; }",
        "type Page<T> = { items: { id: number; data: T }[]; next: number };",
    ] {
        assert!(tsrs_frontend::parse("t.ts", source).is_ok(), "{source}");
    }
}

#[test]
fn a_name_that_is_not_a_parameter_is_still_unknown() {
    let source = "class Q<T> { h: { v: U }[] = []; }";
    let error = tsrs_frontend::parse("t.ts", source).expect_err("U is not declared");
    assert_eq!(error.message, "cannot find type `U`");
}
