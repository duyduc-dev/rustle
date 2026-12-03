//! Unions of objects told apart by `kind`, some of them generic.

use super::errors;
use super::expect_accepted;

fn source(body: &str) -> String {
    format!(
        "interface Ok<T> {{ kind: \"ok\"; value: T; }}\n\
         interface Err {{ kind: \"err\"; message: string; }}\n\
         interface Other {{ kind: \"ok\"; }}\n\
         type Result<T> = Ok<T> | Err;\n\
         function parse(t: string): Result<number> {{\n\
           if (t.length === 0) {{ return {{ kind: \"err\", message: \"empty\" }}; }}\n\
           return {{ kind: \"ok\", value: t.length }};\n\
         }}\n\
         function unwrap<T>(r: Result<T>, fallback: T): T {{ return r.kind === \"ok\" ? r.value : fallback; }}\n\
         function f(n: number, t: string): void {{ {body} }}"
    )
}

#[test]
fn generic_unions_are_accepted() {
    expect_accepted(&source(
        "const r = parse(t); const a: number = unwrap(r, n); \
         const s: Result<string> = {{ kind: \"ok\", value: t }}; \
         const m: Result<number> | null = null; const x: Ok<number> | Err = r; \
         if (r.kind === \"ok\") {{ const v: number = r.value; }} else {{ const e: string = r.message; }}"
            .replace("{{", "{")
            .replace("}}", "}")
            .as_str(),
    ));
}

#[test]
fn generic_unions_are_checked() {
    for (body, message) in [
        (
            "const r: Result<number> = { kind: \"ok\", value: t };",
            "expected `number`, found `string`",
        ),
        (
            "const r = parse(t); const v = r.value;",
            "property `value` does not exist on `Err | Ok<number>`",
        ),
    ] {
        let messages: Vec<String> = errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(messages, [message], "body: {body}");
    }
}
