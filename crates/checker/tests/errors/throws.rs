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

#[test]
fn finally_is_checked_as_a_whole() {
    let found = |body: &str| errors(&format!("function g(n: i32): i32 {{ {body} }}"));
    // The body returns, so the function does.
    assert!(found("try { return 1; } finally { n = 2; }").is_empty());
    assert!(found("try { n = 1; } finally { return 2; }").is_empty());
    assert!(found("try { return 1; } catch (e) { return 2; } finally { n = 3; }").is_empty());
    // Neither does, so the function can end without a value.
    let missing = found("try { n = 1; } finally { n = 2; }");
    assert_eq!(missing.len(), 1, "{missing:?}");
    let missing = found("try { n = 1; } catch (e) { return 2; } finally { n = 2; }");
    assert_eq!(missing.len(), 1, "{missing:?}");
    // What the body assigned is not known in the `finally`.
    let narrowed = errors(
        "function h(n: i32 | null): i32 { let x: i32 | null = 1; \
         try { x = null; } finally { const y: i32 = x; } return 0; }",
    );
    assert_eq!(narrowed.len(), 1, "{narrowed:?}");
    expect_accepted(
        "function h(): i32 { let x: i32 | null = null; \
         try { x = 1; } finally { x = 2; } return x ?? 0; }",
    );
}
