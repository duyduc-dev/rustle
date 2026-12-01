//! `static` members of classes.

use tsrs_frontend::parse;

#[test]
fn static_members_have_rules() {
    let class = "class C { static a: i32 = 1; private static p: i32 = 2; \
                 static readonly r: i32 = 3; static m(): void {} x: i32 = 0; }";
    for (code, message) in [
        ("function f(): void { C.r = 1; }", "`C.r` is readonly"),
        ("function f(): void { C.r++; }", "`C.r` is readonly"),
        (
            "function f(): void { C.m = 1; }",
            "cannot assign to `C.m`: it is a method",
        ),
        ("function f(): i32 { return C.p; }", "`p` is private to `C`"),
        ("function f(): void { C.p += 1; }", "`p` is private to `C`"),
        (
            "function f(): i32 { return C.x; }",
            "`C` has no static member `x`",
        ),
        (
            "function f(): void { C.gone(); }",
            "`C` has no static member `gone`",
        ),
        ("class D { static d: i32 = C.p; }", "`p` is private to `C`"),
        (
            "class D { static d(): i32 { return this.e; } static e: i32 = 1; }",
            "`this` cannot be used in a `static` member",
        ),
        (
            "class D { static d: i32 = D.e; static e: i32 = 1; }",
            "`D.e` is used before its declaration",
        ),
        (
            "const v: i32 = D.d(); class D { static d(): i32 { return 1; } }",
            "`D` is used before its declaration",
        ),
        (
            "class D { static d: i32; }",
            "field `D.d` needs an initial value",
        ),
        (
            "class D { static get d(): i32 { return 1; } }",
            "`static` getters and setters are not supported yet",
        ),
        (
            "class D { static d = 1; static d(): void {} }",
            "`d` is declared twice",
        ),
    ] {
        let source = format!("{class}\n{code}");
        match parse("t.ts", &source) {
            Ok(_) => panic!("expected an error for: {source}"),
            Err(error) => assert_eq!(error.message, message, "{source}"),
        }
    }
    let accepted = "function f(): i32 { C.a += C.a; C.a++; C.m(); return C.a + C.r; }
class D { private static s: i32 = 1; x: i32 = D.s; static a: i32 = C.a; a(): i32 { return D.s; } }
class E { static one(): i32 { return E.two; } static two: i32 = E.three(); static three(): i32 { return 3; } }";
    parse("t.ts", &format!("{class}\n{accepted}")).unwrap();
}
