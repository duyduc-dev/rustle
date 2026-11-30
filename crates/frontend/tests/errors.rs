//! Source that must be rejected, with the position and message we report.

use tsrs_frontend::parse;

/// Checks the whole `file:line:col: error: message` line.
fn expect_error(source: &str, expected: &str) {
    match parse("t.ts", source) {
        Ok(_) => panic!("expected an error for:\n{source}"),
        Err(diagnostic) => assert_eq!(diagnostic.to_string(), expected, "source:\n{source}"),
    }
}

/// Wraps statements in a function and checks only the message.
fn expect_body_error(body: &str, message: &str) {
    let source = format!("function f(n: number): void {{\n{body}\n}}");
    match parse("t.ts", &source) {
        Ok(_) => panic!("expected an error for:\n{source}"),
        Err(diagnostic) => assert_eq!(diagnostic.message, message, "source:\n{source}"),
    }
}

#[test]
fn reports_line_and_column() {
    expect_error(
        "function f(): void {\n  var x: number = 1;\n}",
        "t.ts:2:3: error: `var` is not supported: use `let` or `const`",
    );
}

#[test]
fn counts_columns_in_characters_not_bytes() {
    // `é` is two bytes in UTF-8 but one column.
    expect_error(
        "function f(): void { /* é */ var x: number = 1; }",
        "t.ts:1:30: error: `var` is not supported: use `let` or `const`",
    );
}

#[test]
fn reports_syntax_errors() {
    let error = parse("t.ts", "function f(: void {}").unwrap_err();
    assert_eq!(error.line, 1);
}

#[test]
fn requires_annotations() {
    expect_error(
        "function f(n): void {}",
        "t.ts:1:12: error: parameter `n` needs a type annotation",
    );
    expect_error(
        "function f() {}",
        "t.ts:1:1: error: function `f` needs a return type annotation",
    );
    expect_body_error("let x = 1;", "variable `x` needs a type annotation");
    expect_body_error("let x: number;", "variable `x` needs an initial value");
}

#[test]
fn rejects_unsupported_types() {
    expect_error(
        "function f(s: symbol): void {}",
        "t.ts:1:15: error: unsupported type",
    );
    expect_body_error("let x: void = 1;", "unsupported type");
    expect_body_error("let x: Foo = 1;", "cannot find type `Foo`");
    expect_body_error("let x: { a: number } = 1;", "unsupported type");
    expect_body_error("let x: i32<number> = 1;", "unsupported type");
}

#[test]
fn rejects_unsupported_syntax() {
    expect_body_error(
        "n == 1;",
        "only calls and assignments can be used as statements",
    );
    expect_body_error("if (n == 1) {}", "use `===` instead of `==`");
    expect_body_error("if (n != 1) {}", "use `!==` instead of `!=`");
    expect_body_error("n = n ** 2;", "operator `**` is not supported yet");
    expect_body_error("n = n | 0;", "operator `|` is not supported yet");
    expect_body_error("n ||= 1;", "operator `||=` is not supported");
    expect_body_error("n = Math.floor(n);", "`Math.floor` is not supported");
    expect_body_error("n = Math.PI;", "`Math.PI` is not supported");
    expect_body_error("n = n?.length;", "optional chaining `?.` is not supported");
    expect_body_error(
        "(n > 0 ? f : f)(n);",
        "the `? :` operator is not supported yet",
    );
    expect_body_error(
        "n = n > 0 ? 1 : 2;",
        "the `? :` operator is not supported yet",
    );
    expect_body_error(
        "n = n++;",
        "assignments, `++` and `--` can only be used as statements",
    );
    expect_body_error(
        "do { n--; } while (n > 0);",
        "`do ... while` is not supported yet",
    );
    expect_body_error("a: while (true) {}", "labels are not supported");
    expect_body_error(
        "function g(): void {}",
        "nested functions are not supported yet",
    );
    expect_error(
        "const x: number = 1;",
        "t.ts:1:1: error: only functions, interfaces and classes are allowed at the top level",
    );
    expect_error(
        "async function f(): void {}",
        "t.ts:1:1: error: async functions are not supported yet",
    );
}

#[test]
fn rejects_unsupported_string_syntax() {
    expect_body_error("n = tag`x`;", "tagged templates are not supported");
}

#[test]
fn rejects_unsupported_array_syntax() {
    let message = "spread `...` and empty slots are not supported in arrays";
    expect_body_error("let a: number[] = [1, , 2];", message);
    expect_body_error("let a: number[] = [...a];", message);
    expect_body_error("let a: readonly number[] = [];", "unsupported type");
    expect_body_error(
        "for (n of [1]) {}",
        "declare the loop variable here: `for (const item of items)`",
    );
    expect_body_error(
        "for (const a of a) {}",
        "`a` is used before its declaration",
    );
    expect_body_error(
        "for (const x of [1]) { x = 2; }",
        "cannot assign to `x` because it is a constant",
    );
}

/// The message for a file that must be rejected.
fn message(source: &str) -> String {
    match parse("t.ts", source) {
        Ok(_) => panic!("expected an error for:\n{source}"),
        Err(diagnostic) => diagnostic.message,
    }
}

#[test]
fn rejects_unsupported_type_declarations() {
    let cases = [
        (
            "interface A<T> { x: T; }",
            "generic types are not supported yet",
        ),
        (
            "interface B {} interface A extends B {}",
            "`extends` is not supported yet",
        ),
        (
            "interface A { x?: number; }",
            "optional properties are not supported yet",
        ),
        (
            "interface A { f(): void; }",
            "interfaces can only declare properties so far",
        ),
        ("interface A { x; }", "property `x` needs a type annotation"),
        ("interface A { x: i32; x: i32; }", "`x` is declared twice"),
        ("type A = B; type B = A;", "type `B` refers to itself"),
        (
            "type A = number; interface A {}",
            "type `A` is declared twice",
        ),
        (
            "interface A {} interface A {}",
            "type `A` is declared twice",
        ),
        ("class A {} function A(): void {}", "`A` is declared twice"),
        ("interface Str {}", "`Str` is a reserved type name"),
        ("class Rc {}", "`Rc` is a reserved type name"),
        ("interface u8 {}", "`u8` is a reserved type name"),
        ("interface std {}", "`std` is a reserved type name"),
        (
            "export class A {}",
            "classes cannot be exported to JavaScript yet",
        ),
        (
            "class B {} class A extends B {}",
            "inheritance with `extends` is not supported",
        ),
        (
            "interface B {} class A implements B {}",
            "`implements` is not supported yet",
        ),
        (
            "class A { static x: i32 = 0; }",
            "static members are not supported yet",
        ),
        (
            "class A { x?: i32; }",
            "optional fields are not supported yet",
        ),
        ("class A { x = 0; }", "field `x` needs a type annotation"),
        (
            "class A { #x: i32 = 0; }",
            "`#` names are not supported: use `private`",
        ),
        (
            "class A { protected x: i32 = 0; }",
            "`protected` is not supported: there is no inheritance",
        ),
        (
            "class A { get x(): i32 { return 0; } }",
            "getters and setters are not supported yet",
        ),
        (
            "class A { x: i32 = 0; x(): void {} }",
            "`x` is declared twice",
        ),
        (
            "class A { constructor(private x: i32) {} }",
            "parameter modifiers are not supported: declare the field in the class and assign it \
             in the constructor",
        ),
        (
            "class A { x: i32 = this.y; y: i32 = 0; }",
            "`this` can only be used in a method or constructor",
        ),
        // A field initializer may not use a constructor parameter, as in TS.
        (
            "class A { x: i32 = n; constructor(n: i32) {} }",
            "`n` is used before its declaration",
        ),
        (
            "function f(): void { this.x = 1; }",
            "`this` can only be used in a method or constructor",
        ),
        (
            "class A {} function f(): void { A(); }",
            "`A` is a class: write `new A(...)`",
        ),
        (
            "interface A {} function f(): void { new A(); }",
            "`A` is an interface: write an object literal `{ ... }`",
        ),
        (
            "function f(): void { new Missing(); }",
            "cannot find class `Missing`",
        ),
        (
            "interface A {} function f(a: A): void { const b: A = { ...a }; }",
            "spread `...` is not supported yet",
        ),
        (
            "interface A {} function f(): void { const b: A = { go() {} }; }",
            "methods in object literals are not supported: use a class",
        ),
    ];
    for (source, expected) in cases {
        assert_eq!(message(source), expected, "{source}");
    }
}

#[test]
fn rejects_unsupported_null_syntax() {
    let message = "`undefined` is not supported: use `null`";
    expect_body_error("let a: number | undefined = 1;", message);
    expect_body_error("n = undefined;", message);
    expect_body_error("n = n?.length;", "optional chaining `?.` is not supported");
    expect_body_error("n ??= 1;", "operator `??=` is not supported");
}

#[test]
fn rejects_unsupported_unions() {
    let mixed = "a union can combine either `number`, `i32`, `string` and `boolean`, or object \
                 types with a `kind`";
    expect_body_error("let a: number | number[] = 1;", mixed);
    expect_body_error("let a: (() => void) | string = \"\";", mixed);
    expect_body_error(
        "let a: number | i32 = 1;",
        "`number` and `i32` cannot be in one union: `typeof` calls both \"number\"",
    );
    expect_body_error("let a: null | null = null;", "a type cannot be only `null`");
    expect_body_error(
        "let a: \"x\" | \"y\" = \"x\";",
        "a literal type is only supported for the `kind` of an object type",
    );
    expect_body_error(
        "const t: string = typeof n;",
        "`typeof` can only be used in a check such as `typeof value === \"string\"`",
    );
    let tags = "`typeof` can only be compared with `\"number\"`, `\"string\"` or `\"boolean\"`";
    expect_body_error("if (typeof n === \"object\") {}", tags);
    expect_body_error("if (typeof n === \"i32\") {}", tags);
    expect_body_error("if (typeof n === n) {}", tags);
}

#[test]
fn unions_are_the_same_however_written() {
    let program = parse(
        "t.ts",
        "function f(a: string | number, b: (number | string) | null, c: number | number): void {}",
    )
    .unwrap();
    let types: Vec<String> = program.functions[0]
        .params
        .iter()
        .map(|param| format!("{:?}", param.ty))
        .collect();
    assert_eq!(
        types,
        [
            "Union([Number, String])",
            "Nullable(Union([Number, String]))",
            "Number"
        ]
    );
}

#[test]
fn rejects_bad_names() {
    expect_body_error("n = missing;", "cannot find name `missing`");
    expect_body_error("n = NaN;", "cannot find name `NaN`");
    expect_body_error("missing();", "cannot find function `missing`");
    // A Rust function that exists but was not declared in this file.
    expect_body_error("drop(n);", "cannot find function `drop`");
    expect_body_error("let __x: number = 1;", "`__x` is a reserved name");
    expect_body_error(
        "let $x: number = 1;",
        "`$x`: names may only use ASCII letters, digits and `_`",
    );
    expect_error(
        "export function wasm(): void {}",
        "t.ts:1:17: error: `wasm` is a reserved name and cannot be exported",
    );
}

#[test]
fn allows_reserved_export_names_on_private_functions() {
    assert!(parse("t.ts", "function wasm(): void {}").is_ok());
}

#[test]
fn rejects_redeclaring_builtins() {
    expect_error(
        "function toI32(x: number): number { return x; }",
        "t.ts:1:10: error: `toI32` is a built-in function",
    );
    expect_body_error("let toI32: number = 1;", "`toI32` is a built-in function");
}

#[test]
fn renders_the_source_line_a_caret_and_help() {
    let source = "function f(s: symbol): void {}";
    let error = parse("t.ts", source).unwrap_err();
    assert_eq!(
        error.render(source),
        "t.ts:1:15: error: unsupported type\n  \
         1 | function f(s: symbol): void {}\n    \
         |               ^\n    \
         = help: the types supported so far are `number`, `i32`, `boolean`, `string`, interfaces, classes and arrays of these"
    );
}

#[test]
fn rendering_many_errors_matches_rendering_each() {
    let source = "function f(s: symbol): void {}\nfunction g(): void {}";
    let error = parse("t.ts", source).unwrap_err();
    let both = vec![error.clone(), error.clone()];
    assert_eq!(
        tsrs_frontend::Diagnostic::render_all(&both, source),
        [error.render(source), error.render(source)]
    );
}

#[test]
fn rejects_redeclaration() {
    expect_body_error(
        "let x: number = 1;\nlet x: number = 2;",
        "`x` is already declared in this scope",
    );
    expect_body_error(
        "let n: number = 1;",
        "`n` is already declared in this scope",
    );
    expect_error(
        "function f(): void {}\nfunction f(): void {}",
        "t.ts:2:10: error: function `f` is declared twice",
    );
}

#[test]
fn rejects_use_before_declaration() {
    expect_body_error(
        "let x: number = x + 1;",
        "`x` is used before its declaration",
    );
    // In Rust this would silently read the outer `x`. In TS it is an error.
    expect_body_error(
        "let x: number = 1;\n{\n  n = x;\n  let x: number = 2;\n}",
        "`x` is used before its declaration",
    );
}

#[test]
fn rejects_assignment_to_constants() {
    expect_body_error(
        "const x: number = 1;\nx = 2;",
        "cannot assign to `x` because it is a constant",
    );
    expect_body_error(
        "for (const i: number = 0; i < n; i++) {}",
        "cannot assign to `i` because it is a constant",
    );
}

#[test]
fn rejects_jumps_outside_loops() {
    expect_body_error("break;", "`break` is only allowed inside a loop");
    expect_body_error("continue;", "`continue` is only allowed inside a loop");
}

#[test]
fn rejects_unsupported_closure_syntax() {
    expect_body_error(
        "let g: () => void = () => {};",
        "this arrow function needs a return type annotation",
    );
    expect_body_error(
        "let g: (x: number) => void = (x): void => {};",
        "parameter `x` needs a type annotation",
    );
    expect_body_error(
        "let g: () => void = function (): void {};",
        "`function` expressions are not supported: use an arrow function",
    );
    expect_body_error(
        "let g: () => void = async (): Promise<void> => {};",
        "async functions are not supported yet",
    );
    expect_body_error(
        "let g: () => void = (): void => { g(); };",
        "`g` is used before its declaration",
    );
    expect_body_error(
        "while (true) { let g: () => void = (): void => { break; }; }",
        "`break` is only allowed inside a loop",
    );
    expect_body_error(
        "for (let i: number = 0; i < n; n = [1].reduce((a: number, b: number): number => a, 0)) {}",
        "an arrow function cannot be written in the update of a `for`",
    );
}

#[test]
fn knows_what_closures_capture() {
    let program = parse(
        "t.ts",
        "function f(a: number): void { let b: number = 0; let c: number = 0; \
         const g: () => void = (): void => { const h: () => void = (): void => { b = a; }; }; \
         c = 1; }",
    )
    .unwrap();
    let function = &program.functions[0];
    // Parameters and variables are numbered in order: a, b, c, g, h.
    let mut captured: Vec<_> = function.captured.iter().copied().collect();
    captured.sort();
    assert_eq!(captured, [0, 1]);
    assert_eq!(
        function.assigned_by_closures.iter().collect::<Vec<_>>(),
        [&1]
    );
}

#[test]
fn rejects_unsupported_object_unions() {
    let shapes = "interface C { kind: \"c\"; } interface P { x: number; } class K {}";
    let cases = [
        (
            "type U = C | P;",
            "`P` cannot be in a union without a `kind`",
        ),
        ("type U = C | K;", "class `K` cannot be in a union yet"),
        (
            "interface D { kind: \"c\"; } type U = C | D;",
            "`C` and `D` have the same `kind`, \"c\"",
        ),
        (
            "interface D { name: \"x\"; }",
            "only a property named `kind` can have a literal type",
        ),
        (
            "class L { kind: \"l\"; constructor() { this.kind = \"l\"; } }",
            "only interfaces and object types can have a literal `kind`",
        ),
        (
            "interface D { kind: \"d\" | \"e\"; }",
            "a literal type is only supported for the `kind` of an object type",
        ),
        (
            "interface D { kind: \"d\"; } type Result = C | D;",
            "`Result` is a reserved type name",
        ),
    ];
    for (source, expected) in cases {
        assert_eq!(message(&format!("{shapes} {source}")), expected, "{source}");
    }
}

#[test]
fn rejects_unsupported_switch_syntax() {
    let subject = "`switch` is only supported on the `kind` of a variable";
    expect_body_error("switch (n) { default: break; }", subject);
    expect_body_error("switch (a.b.kind) { default: break; }", subject);
    expect_body_error("switch (n.kind) {}", "this `switch` has no cases");
    expect_body_error(
        "switch (n.kind) { case 1: break; }",
        "each `case` must be a string",
    );
    expect_body_error(
        "switch (n.kind) { default: return; case \"a\": return; }",
        "`default` must come last",
    );
    expect_body_error(
        "switch (n.kind) { case \"a\": continue; }",
        "`continue` is only allowed inside a loop",
    );
    expect_body_error(
        "switch (n.kind) { case \"a\": const f: () => void = (): void => { break; }; }",
        "`break` is only allowed inside a loop",
    );
}

#[test]
fn type_names_are_followed() {
    let program = parse(
        "t.ts",
        "type Shape = Round | B; type Round = A | C; interface A { kind: \"a\"; } \
         interface B { kind: \"b\"; } type C = { kind: \"c\" }; type Id = number | string; \
         function f(s: Shape | null, i: Id): void {}",
    )
    .unwrap();
    let types: Vec<String> = program.functions[0]
        .params
        .iter()
        .map(|param| format!("{:?}", param.ty))
        .collect();
    assert_eq!(
        types,
        [
            "Nullable(Tagged([\"A\", \"B\", \"C\"]))",
            "Union([Number, String])"
        ]
    );
    let tags: Vec<_> = program.types.iter().map(|t| t.tag.clone()).collect();
    assert_eq!(tags, ["a", "b", "c"].map(|tag| Some(tag.to_string())));
}

#[test]
fn only_part_of_document_is_supported() {
    let help = "tsrs supports `document.getElementById(id)` and `document.createElement(tag)`";
    for (body, message) in [
        (
            "document.querySelector(\"p\");",
            "`document.querySelector` is not supported",
        ),
        (
            "let t: string = document.title;",
            "`document.title` is not supported",
        ),
        (
            "let d: number = document;",
            "`document` cannot be used as a value",
        ),
    ] {
        let source = format!("function f(): void {{\n{body}\n}}");
        let error = parse("t.ts", &source).unwrap_err();
        assert_eq!(error.message, message, "source:\n{source}");
        assert_eq!(error.help.as_deref(), Some(help), "source:\n{source}");
    }
    expect_body_error("window.alert(\"x\");", "`window.alert` is not supported");
}

#[test]
fn names_of_the_loader_cannot_be_exported() {
    for name in ["makeClosure", "wasm_bindgen_x"] {
        let source = format!("export function {name}(): void {{}}");
        assert!(parse("t.ts", &source).is_err(), "{name}");
    }
}

#[test]
fn element_type_names_are_taken() {
    expect_error(
        "interface HTMLElement { a: number; }",
        "t.ts:1:11: error: `HTMLElement` is a reserved type name",
    );
    expect_error(
        "type HTMLElement = number;",
        "t.ts:1:6: error: `HTMLElement` is a reserved type name",
    );
    for name in ["HTMLInputElement", "KeyboardEvent"] {
        expect_error(
            &format!("interface {name} {{ a: number; }}"),
            &format!("t.ts:1:11: error: `{name}` is a reserved type name"),
        );
    }
}

#[test]
fn only_programs_that_mention_the_page_need_one() {
    let uses_dom = |source: &str| parse("t.ts", source).unwrap().uses_dom;
    assert!(!uses_dom("function f(): void {}"));
    assert!(uses_dom("function f(e: HTMLElement): void {}"));
    assert!(uses_dom("function f(e: HTMLInputElement | null): void {}"));
    assert!(uses_dom("function f(e: KeyboardEvent): void {}"));
    assert!(uses_dom("function f(e: HTMLElement[] | null): void {}"));
    assert!(uses_dom(
        "function f(): void { document.createElement(\"p\"); }"
    ));
    // The file's own `document` is not the browser's.
    assert!(!uses_dom(
        "function f(document: number): number { return document; }"
    ));
}
