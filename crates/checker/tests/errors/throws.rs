//! `Error`, `throw` and `try` / `catch`.

use super::errors;
use super::expect_accepted;

fn source(body: &str) -> String {
    format!("function f(n: i32, t: string): void {{ {body} }}")
}

#[test]
fn errors_are_checked() {
    for (body, message) in [
        ("throw n;", "only an `Error` can be thrown, found `i32`"),
        (
            "throw \"text\";",
            "only an `Error` can be thrown, found `string`",
        ),
        (
            "try { n = 1; } catch (e) { n = e.code; }",
            "property `code` does not exist on `Error`",
        ),
        (
            "try { n = 1; } catch (e) { const x: i32 = e.message; }",
            "expected `i32`, found `string`",
        ),
        (
            "try { n = 1; } catch (e) { console.log(e); }",
            "a `Error` cannot be printed yet",
        ),
        (
            "const x: Error = \"text\";",
            "expected `Error`, found `string`",
        ),
        (
            "const x: string = new Error(\"a\");",
            "expected `string`, found `Error`",
        ),
        ("const x = new Error(n);", "expected `string`, found `i32`"),
    ] {
        let found: Vec<String> = errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(found, [message], "{body}");
    }
}

#[test]
fn errors_are_accepted() {
    expect_accepted(&source(
        "try { n = 1; } catch (e) { t = e.message; t = e.name; const same: Error = e; \
         const range: boolean = e instanceof RangeError; const copy: Error = e as Error; } \
         const made: Error = new TypeError(\"x\"); const r: RangeError = new RangeError(`y${n}`); \
         try { throw made; } catch {} \
         try { n = 2; } catch (e) { if (e instanceof Error) { t = e.message; } } \
         try { throw new Error(\"a\"); } catch (e) { n = 3; }",
    ));
    // A caught error can be thrown again.
    expect_accepted(
        "function g(n: i32): void { try { throw new Error(\"x\"); } catch (e) { throw e; } }",
    );
}
