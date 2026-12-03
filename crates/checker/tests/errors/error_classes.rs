//! A class that extends `Error`.

use super::{errors, expect_accepted};

const NOT_FOUND: &str = "class NotFound extends Error { code: i32; \
    constructor(message: string, code: i32) { super(message); this.code = code; } }\n";

fn messages(source: &str) -> Vec<String> {
    errors(source).into_iter().map(|e| e.message).collect()
}

#[test]
fn error_classes_are_accepted() {
    expect_accepted(&format!(
        "{NOT_FOUND}class Plain extends Error {{}}\n\
         class Range2 extends RangeError {{ constructor() {{ super(\"r\"); }} }}\n\
         function f(n: i32): string {{ try {{ if (n > 0) {{ throw new NotFound(\"a\", n); }} \
           throw new Plain(); }} catch (e) {{ if (e instanceof NotFound) {{ return e.message + e.code; }} \
           const x: Error = new Plain(\"p\"); return (e as Error).message + x.name; }} }}"
    ));
}

#[test]
fn error_classes_are_checked() {
    for (source, message) in [
        (
            format!("{NOT_FOUND}function f(): void {{ throw new NotFound(1, 2); }}"),
            "expected `string`, found `number`",
        ),
        (
            "class P { x: i32 = 1; }\nfunction f(): void { throw new P(); }".to_string(),
            "only an `Error` can be thrown, found `P`",
        ),
        (
            "class P { x: i32 = 1; }\nfunction f(): void { const e: Error = new P(); }".to_string(),
            "expected `Error`, found `P`",
        ),
        (
            format!(
                "{NOT_FOUND}class Other {{ x: i32 = 1; }}\n\
                 function f(): boolean {{ const e: Error = new NotFound(\"a\", 1); return e instanceof Other; }}"
            ),
            "`instanceof` needs a value of an interface or a base class, found `Error`",
        ),
    ] {
        assert_eq!(messages(&source), [message], "source:\n{source}");
    }
}
