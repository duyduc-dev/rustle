# Project brief: TS-like language that compiles to Rust, then to Wasm / native

## 1. Idea

Write code in a TypeScript-like syntax, while the real execution core is Rust.

- Surface: TS-like syntax (function, class, interface, type annotations).
- Inside: a compiler (written in Rust) translates the code into Rust source.
  `rustc` then compiles that Rust to:
  - Wasm (`wasm32-unknown-unknown`) for the browser. Frontend first.
  - Native binary for the server (no Node.js). Later phase.
- Goal: performance for CPU-heavy logic, with familiar syntax. This is NOT full
  TypeScript. It is a restricted, statically typed subset. No `any`, `eval`,
  prototype tricks, or dynamic property adding in v1.
- The generated Rust must be simple and readable, with a comment pointing back
  to the source line (`// from app.ts:12`).

## 2. About the author

- Experienced TypeScript developer, Rust beginner.
- Knows basic ownership, borrowing, `Vec`, `HashMap`, `String` vs `&str`,
  `Option`, `Result`.
- Does NOT know `Rc`/`RefCell`/`Arc`/traits/lifetimes/async well yet.
- So: keep Rust code simple, avoid lifetimes, macros and unsafe unless
  necessary, and explain every new Rust concept the first time it appears
  (short, with a TS comparison).

## 3. Build architecture

Pipeline:

```
app.ts-like source
  -> parse (oxc_parser; reject unsupported syntax with clear errors)
  -> check (own type checker for the subset; v1 requires explicit type annotations)
  -> typed AST
  -> codegen (typed AST -> Rust source, with source-line comments)
  -> cargo / wasm-pack -> .wasm + JS loader (browser)   [later: native binary]
```

Cargo workspace (working name: `tsrs`):

```
tsrs/
  crates/
    frontend/   # parse via oxc, validate allowed syntax
    checker/    # types for the subset, diagnostics with spans
    codegen/    # typed AST -> Rust source (start with string templates)
    cli/        # `tsrs build <file>`, later `watch` and `serve`
    rt-core/    # runtime helpers used by generated code (strings, arrays, maps)
    rt-web/     # browser runtime (DOM via web-sys, batched updates)
    rt-console/ # console.log (added in M9b)
    rt-server/  # (later) fs, http, async on tokio
  examples/
  tests/        # snapshot tests: input.ts -> expected.rs, plus run tests
```

Type mapping (v1):

| Source | Rust |
|---|---|
| `number` | `f64` (add `i32`/`u8` etc. as explicit types early) |
| `boolean` | `bool` |
| `string` | `Rc<str>` (or `String`; pick one and document why) |
| `T[]` | `Rc<RefCell<Vec<T>>>` |
| interface / object type | `struct` |
| class | `struct` + `impl` (no inheritance in v1) |
| `T \| null` | `Option<T>` |
| `A \| B` | generated `enum` |
| closures | `Rc<dyn Fn(..)>` |
| `Map<K,V>` | `Rc<RefCell<HashMap<K,V>>>` |

Rules:

- DOM is accessed only through rt-web (JS glue). Keep the JS/Wasm boundary
  coarse: pass handles/ints, batch DOM updates per frame.
- Server-only APIs must be a compile error in browser builds, and vice versa.
- Shared state in the server target will need `Arc<Mutex<..>>` instead of
  `Rc<RefCell<..>>`. Do not solve it now, but do not block it either.

## 4. Plan (small milestones; stop and show after each)

**M1. Hello wasm**
- Hand-write Rust `fib(n: f64) -> f64` with `#[wasm_bindgen]`.
- Build with wasm-pack (`--target web`), load in an HTML page, show `fib(30)`.
- Acceptance: page runs in the browser; README explains each command.

**M2. Functions end to end**
- Parse + codegen for: number/boolean, let/const, if/else, while/for, function
  calls, return.
- `tsrs build examples/fib.ts` outputs `fib.rs`, then `.wasm`, then runs in browser.
- Snapshot test: `fib.ts` -> expected `fib.rs`.
- Benchmark: `fib(40)` and a big numeric loop, plain JS vs generated Wasm.
  Print the numbers. Be honest if Wasm is not faster.

**M3. Checker v1**
- Explicit annotations only. Clear errors with `file:line:col`.
- Reject unsupported syntax with a helpful message.

**M4. Data**
- Strings, arrays, interfaces/objects, classes, Option (`T | null`).

**M5. Closures + unions**
- `Rc<dyn Fn>`, generated enums, narrowing via `typeof` and `=== null`.

**M6. Browser/DOM runtime**
- rt-web: create element, set text, add click listener, batched updates.
- Demo: a counter component written in the TS-like syntax.

**M7. Developer experience**
- Watch mode, dev server, Rust-error-to-source mapping where feasible,
  `wasm-opt` for release.

**Later phase (do not start until told to)**
- Native target + rt-server (tokio, hyper), async/await, shared modules between
  browser and server code.

## 5. Working agreement

- Before each milestone, give a 5-10 line plan and wait for OK if it involves a
  design choice (e.g. `String` vs `Rc<str>`, string templates vs `syn`/`quote`).
- After each milestone: summarize what was built, how to run it, and which Rust
  concepts appeared (with short TS comparisons).
- Show generated Rust next to the source in examples, with comments.
- Write tests as you go. Commit per milestone with clear messages.
- If something is harder than expected or the performance claim does not hold,
  say so plainly.
- Check current versions of crates/tools (oxc, wasm-bindgen, wasm-pack,
  web-sys) before pinning, and report the choice.

## Decisions

Added after the original brief.

| Date | Decision |
|---|---|
| 2026-11-29 | The repository folder stays `rustle` and is the workspace root (no nested `tsrs/`). The CLI is named `tsrs`. |
| 2026-11-29 | Compiler crates are created by the milestone that first needs them, with no empty stubs. |
| 2026-11-29 | Pinned for M1: `wasm-bindgen` 0.2.130, built with wasm-pack 0.15.1 and rustc 1.100.0. |
| 2026-11-29 | M2: Rust is generated with string templates, not `syn`/`quote`, which would drop the source comments. |
| 2026-11-29 | M2: source names are kept (`sumTo`); names that are special in Rust are escaped or renamed. |
| 2026-11-29 | M2: snapshots are plain `.rs` files (no `insta`); the CLI uses only the standard library. |
| 2026-11-29 | M2: `oxc` crates pinned to exactly 0.160.0. |
| 2026-11-29 | M2 finding: `number` as `f64` makes `%`-heavy loops about 20x slower than V8. Explicit integer types are needed for performance (not yet scheduled). |
| 2026-11-29 | M3: `i32` added. Overflow, `% 0` and invalid conversions stop the program instead of wrapping. |
| 2026-11-29 | M3: `/` always gives `number`; `i32` converts to `number` automatically, the reverse needs `toI32`. |
| 2026-11-29 | M3: type annotations stay required on all variables. |
| 2026-11-29 | M3: the checker produces a separate typed tree, the only input `codegen` accepts. |
| 2026-11-29 | M3 finding: overflow checks are nearly free in a tight loop but cost about 1.5-1.7x on recursive `i32` code. |
| 2026-11-29 | M4 is split into four steps: strings, arrays, objects, `T \| null` (with `=== null` narrowing and `??` pulled forward from M5). |
| 2026-11-29 | M4: strings are UTF-16 (`Str`, an `Rc<Vec<u16>>`), not `Rc<str>` or `String` as in the type table above, so `length` and indexing match JS. |
| 2026-11-29 | M4: arrays will be an `Array<T>` runtime type, `.length` is `i32`, bad indexes stop, objects are shared, types match by name, cycles leak, and exports accept only numbers, booleans and strings. |
| 2026-11-29 | M4a: pinned `ryu-js` 1.0.4 and `js-sys` 0.3.107. The runtime source is copied into each generated crate. |
| 2026-11-29 | M4a: works around LLVM issue 246503 (`c * (0.0 / x)` miscompiled) by emitting `__div(a, b)`. Remove once `rustc` ships a fixed LLVM. |
| 2026-11-29 | M4a finding: string indexing is about 16x slower than V8 and number formatting about 7.6x slower. Appending is faster. |
| 2026-11-29 | M4b: one-character strings are stored without allocating, and `s === "x"` builds no string. |
| 2026-11-29 | M4b (pulled forward from M7): stops report the source line, and the Wasm instance is replaced after each stop. |
| 2026-11-29 | M4b: `for ... of` takes its element type from the array. `types/tsrs.d.ts` types `pop()` as `T`. |
| 2026-11-29 | M4b: indexes go through an `Index` trait with an integer shortcut for `i32`. |
| 2026-11-29 | M4b open problem: endless recursion that builds strings in each call leaves the module unusable until reload. |
| 2026-11-29 | M4c: objects are `Rc<Struct>` with a cell per field (`Cell<T>` or the runtime `Field<T>`), instead of one `RefCell` per object as first planned. |
| 2026-11-29 | M4c: constructors must give every field a value before using `this`. Parameter properties are rejected because Node cannot run them. |
| 2026-11-29 | M4c: `===` compares object identity. `private` and `readonly` are enforced. |
| 2026-11-29 | M4d: `T \| null` is `Option<T>`. Only variables and parameters are narrowed, by checks and by assignment. Each use unwraps. |
| 2026-11-29 | M4d: recursive functions that keep values in Wasm memory check the stack; purely numeric ones do not. |
| 2026-11-29 | M4d: types that can refer to themselves implement `Drop` so long chains are freed without deep recursion. This closes the open M4b problem. |
| 2026-11-29 | `%` on two `number` values takes an integer shortcut for whole numbers (`__rem`). The `%` benchmark went from 20x slower than Node to 1.4x slower. |
| 2026-11-29 | M5 is split into three steps: closures with array methods, simple unions, object unions with a `kind` field. |
| 2026-11-29 | M5a: function values are `Rc<dyn Fn>`. A captured variable that is reassigned lives in a shared cell, so closures behave as in JS. Arrow functions written into array methods stay plain Rust closures. |
| 2026-11-29 | M5a: arrow functions need annotations. Variables that a closure assigns are never narrowed. `find` is left out because it returns `undefined`. |
| 2026-11-29 | M5a: a loop variable that only the `for` update changes is copied into closures instead of shared. Arrow functions are not allowed in the update. |
| 2026-11-29 | M5a: captured values that can lead to more closures are wrapped in `Captured`, so long chains are freed without deep recursion. |
| 2026-11-29 | Open problem (since M4d): memory held by a call that the JS engine ends with `RangeError` is never freed, and enough repeats leave the module unusable. |
| 2026-11-29 | Fixed that open problem: every export goes through a wrapper that records the call, and a call that never finished leads to a fresh instance. This also covers running out of memory inside Wasm. |
| 2026-11-29 | M5b: unions of `number`, `i32`, `string` and `boolean` (optionally `null`) become one generated `enum` per set of members. `number \| i32` is rejected. |
| 2026-11-29 | M5b: narrowing now tracks which kinds a variable can still hold. Before a check, a union can only be stored, passed on, checked or put in a template literal. |
| 2026-11-29 | M5b: unions with objects, literal types and `type` names for unions are left for M5c. |
| 2026-11-29 | M5c: unions of object types told apart by a literal `kind` become an `enum` of `Rc` handles, named after the `type` that declares them. `kind` is not stored. |
| 2026-11-29 | M5c: `type` names any type. `switch` works on `variable.kind` only, without fall-through, with `default` last. |
| 2026-11-29 | M5c: a union field that leads back to its owner is a `Chained`, freed without deep recursion. M5 is complete. |
| 2026-11-30 | Pinned for M6: `web-sys` 0.3.107, matching `js-sys` 0.3.107 and `wasm-bindgen` 0.2.130 (the newest releases when checked). |
| 2026-11-30 | M6: the page uses real DOM names (`document.getElementById`, `appendChild`, `textContent`), so editors can type them. Only a small subset exists. |
| 2026-11-30 | M6: `addEventListener` takes `"click"` and an arrow function written in place, because JS ignores a function added twice and tsrs function values cannot be compared. |
| 2026-11-30 | M6: `textContent` writes are delayed until something else needs the page or the call ends. It only speeds up repeated writes to one element (42 ms to 6 ms), and costs nothing measurable elsewhere. |
| 2026-11-30 | M6: after a stop the page's listeners are switched off in JavaScript, and the generated page offers to start again. `wasm-bindgen` alone would let one old listener run on the new instance. |
| 2026-11-30 | M6: programs that use the page count the calls under way, since the DOM can call back into Wasm. A generated page runs an exported `main(): void` on load. |
| 2026-11-30 | M6 finding: DOM-heavy code is 1.4x to 2.9x slower than plain JS. A listener that uses its own element leaks that element. |
| 2026-11-30 | M7: `watch` and `serve` use only the standard library: the file's text is compared every 200 ms, and a small server on `127.0.0.1` reloads pages through a script it adds to them. |
| 2026-11-30 | M7: all generated crates in `build/` share `build/.cargo-target`, so libraries compile once. Each crate therefore has its own package name. |
| 2026-11-30 | M7: a quick build is the release build without link-time optimization and `wasm-opt`. A debug build was rejected: up to 36x slower to run. |
| 2026-11-30 | M7: `wasm-opt` stays at the level `wasm-pack` uses. Other levels measured the same. |
| 2026-11-30 | After M7 the author chose more of the DOM as M8: removal, attributes, inputs and more events. |
| 2026-11-30 | M8: `HTMLInputElement` is a type of its own in the checker and the same type in Rust. Only `createElement("input")` gives one; `instanceof` is not supported. |
| 2026-11-30 | M8: only a `keydown` listener receives the event, with `key` alone. |
| 2026-11-30 | M8: `className` and `id` are read and written as the attributes they reflect. |
| 2026-11-30 | M8 finding: removing or moving a focused input runs its listeners at once, so every operation that can do this counts as calling out. |
| 2026-11-30 | M8 finding: removal makes the listener leak common. Not solved; listeners that hold only an `id` do not leak. Attributes and input values are 7x to 11x slower than plain JS. |
| 2026-11-30 | The author asked for short files with one job each. Items were moved without changes, then long functions broken up; generated Rust and error messages were checked to be identical. |
| 2026-11-30 | The runtime libraries are copied into generated crates as folders of files, from a list that a test checks. |
| 2026-11-30 | M9 adds everyday language features in three steps: `? :`, `Math` and `**`; then `console.log` and string methods; then array methods. |
| 2026-11-30 | M9a: the author chose speed for `sin`, `cos`, `tan`, `exp`, `log`, `log10` and `atan2` (Rust's math library, last digit may differ from JS). `pow`, `**` and `random` call JavaScript. |
| 2026-11-30 | M9a: `abs`, `min` and `max` of `i32` values stay `i32`. |
| 2026-11-30 | M9a finding: `x ** 0.5` is 13x slower than plain JS, which replaces it with a cheaper operation. |
| 2026-11-30 | M9b: the author chose that `console.log` prints every value, objects and arrays too. Values are copied into real JavaScript values, without recursion, keeping shared and cyclic references and class names. |
| 2026-11-30 | M9b: properties print in the order the type declares them, `kind` first; functions print without a name. |
| 2026-11-30 | M9b: string methods are Rust code on `Str` that gives JavaScript's results, checked against Node. `replace` and `split` take text only; `charCodeAt` needs its argument, as in TypeScript. |
| 2026-11-30 | M9b finding: string literals are allocated at every use, which makes `indexOf("abc")` in a loop 1.7x slower than plain JS (faster than JS with the literal in a variable). Not changed yet. |
| 2026-11-30 | M9b finding: `toUpperCase` and `toLowerCase` differ for 41 characters, because Rust 1.100.0 follows Unicode 18 and Node 26.13 Unicode 17. Left as it is. |
| 2026-12-01 | M9c: the author chose that `find` is allowed only as `items.find(...) ?? null`. |
| 2026-12-01 | M9c: `sort` requires a comparison and is a merge sort of our own, since Rust's sort may stop the program on an inconsistent one. With such a comparison the order differs from JS. |
| 2026-12-01 | M9c: `indexOf` and `includes` work on numbers, booleans, strings, objects and elements; `join` on numbers, booleans and strings; `concat` takes arrays only. |
| 2026-12-01 | M9c finding: sorting is 1.8x to 2.7x faster than plain JS; searching number arrays is 2x slower and `join` of numbers 1.6x slower. |
| 2026-12-01 | M9d: the author asked for every `console` method. Each copies its values and calls the real method; `assert` needs a `boolean` and copies only when it is false. `trace` shows Wasm frames. |
| 2026-12-01 | M9d finding: the generated page treated every `console.error` as a stop report, and failed on an object with a `toString` property. Fixed. |
| 2026-12-01 | The author asked for recommended items to be implemented one after another without asking, until they say stop. The native phase is not included. |
| 2026-12-01 | M10: each string literal longer than one character is made on first use and kept, in a list indexed by a number the compiler gives it. Chosen over compile-time UTF-16 data, which needs more advanced Rust in the generated code. `searchText` went from 51 to 21 ms. |
| 2026-12-01 | M11: `x ** 2` and `x ** 0.5` are computed in Wasm, after checking 20 million inputs each against `Math.pow`; other exponents still call JavaScript. |
| 2026-12-01 | M11: whole numbers and ASCII case changes have their own short paths. Strings still take two allocations each, which is most of what is left. |
| 2026-12-01 | M11 finding: smaller stack frames mean a deep recursion may now end in the engine's `RangeError` before our own stop. Both were already allowed. |
| 2026-12-01 | M12a: `querySelector` gives an input where TypeScript's types would, and the program stops if the element found is another kind. This is how inputs of the page's own HTML are reached. |
| 2026-12-01 | M12a: `classList` and `style` are not values of their own; a property or method of one is used at once. `style` accepts a fixed list of common names after a dot. |
| 2026-12-01 | M12a: `querySelectorAll` is left out: TypeScript gives it a type that is not an array. |
| 2026-12-01 | M12b: timers use the browser's own, behind the same guard as listeners. A timer may be given any `() => void`, unlike a listener, since JavaScript runs each timer separately. |
| 2026-12-01 | M12b: `SubmitEvent` is a type of its own with `preventDefault()` only. |
| 2026-12-01 | Finding: the listener leak cannot be fixed in a small step, since the Rust handle keeps an element alive from outside JavaScript's garbage collector. It would take new element handles. Left documented. |
| 2026-12-01 | Finding: `talc` 5.1.1 and `rlsf` 0.2.3 as memory allocators were no faster than Rust's default on any benchmark and up to 1.9x slower, though 5 to 8 KB smaller. The default stays. |
| 2026-12-01 | M14: numbers are read by Rust code that follows JavaScript's rules, checked on random input, rather than by calling JavaScript. This keeps the core runtime free of the browser. |
| 2026-12-01 | M14: `parseInt` follows V8 for large values in unusual radices only up to the processor's rounding, which JavaScript allows to differ. |
| 2026-12-01 | M14 finding: reading numbers is 4x slower than plain JS and `toFixed` 2x slower. |
| 2026-12-01 | M15: top-level variables are `thread_local` statics, filled in order by a generated function that runs when the module loads. Reading one too early stops, as JavaScript throws. |
| 2026-12-01 | M15: a function copies each top-level `const` it uses into a local, so that narrowing works; a top-level `let` is never narrowed. |
| 2026-12-01 | M15: after a stop the variables start again, since the instance is replaced. |
| 2026-12-01 | M16: `unshift` takes one item, like `push`. `shift` on an empty array stops when its value is used, like `pop`. |
| 2026-12-01 | M17: bit operators give an `i32` (`>>>` a `number`), and convert a `number` as JavaScript does. |
| 2026-12-01 | M17: `do ... while` and `??=`, `&=` and the others are rewritten in the front end into forms that exist, so the checker needs no new rules. `?.` is left for later: TypeScript gives it `undefined`. |
| 2026-12-01 | M18: `at` is allowed only on the left of `??`, with any fallback, since JavaScript gives `undefined` there. `find` stays `?? null` only, as chosen earlier. |
| 2026-12-01 | M19: `?.` is allowed only before `??`, beside `===` against what is never `null`, and as a statement: there the `undefined` of JavaScript cannot be told from `null`. |
| 2026-12-01 | M20: `Map` and `Set` are the runtime's own: entries in a list with gaps where removed, and a table from key to place. Gaps are closed only while no loop runs, which keeps loops as in JavaScript. |
| 2026-12-01 | M20: a table frees its keys and values through `release`, so that chains of any length are freed without deep recursion; `forEach` counts as a call in the recursion analysis. |
| 2026-12-01 | M20: `get` is allowed only beside `??`, like `at`. Keys are strings, numbers, booleans and objects. |
| 2026-12-01 | M21: maps use a quick hash of our own (`rt-core/src/hash.rs`) in place of Rust's, which in Wasm has no randomness to protect with anyway. Counting words went from 57 to 36 ms (plain JS: 12), a set from 74 to 33 ms (plain JS: 59). Revisit for a native server. |
| 2026-12-01 | M22: objects can be destructured into plain names, and a map's pairs in `for ... of`. Arrays cannot, since JavaScript gives `undefined` past their end. |
| 2026-12-01 | M23: `...` in an object literal takes only the type being made, so that every property has a value; in an array literal the item type must match exactly. Not in calls. |
| 2026-12-01 | M24: a type of literal texts is a plain `Str` in Rust, not an `enum`. Every string operation works on it unchanged, and the checker alone keeps other texts out. A check on a `string` does not make it one of them. `switch` on a string matches its position among the cases' texts. |
| 2026-12-01 | M25: a parameter's default value becomes a generated function that a call leaving the argument out calls, so it is evaluated as in JS and no call site copies the expression. It cannot use parameters or `this`. `?` parameters are rejected: `=== null` on one would differ from JS. |
| 2026-12-01 | M26: `querySelectorAll` may only be gone through (`Array.from`, `...`, `for ... of`), since JavaScript gives a `NodeList` there, not an array. `Array.from(x)` is read as `[...x]`. |
| 2026-12-01 | M27: a `Str` holds up to 7 UTF-16 units itself (16 bytes instead of 8), and a longer text behind an `Rc` as before. Short ASCII literals come from the `const fn` `Str::ascii`, which let the compiler fold comparisons: a `switch` on text unions went from 102 to 26 ms. A `const { ... }` block around it was slower (62 ms). Limits of 3 and 5 units were measured: 7 did best. |
| 2026-12-01 | Looked at Wasm SIMD (`-C target-feature=+simd128`) for the array benchmarks: no change beyond the usual spread, since the standard library is prebuilt without it and the loops do not vectorize. Not used. |
| 2026-12-01 | M28: `throw new Error(m)` (also `RangeError`, `TypeError`) stops the program with the message. There is no `try`: with `panic = "abort"` nothing can catch it, and catching would need every function to return a `Result`. |
| 2026-12-01 | M31: browser tests found that a delayed `textContent` write could run a `blur` or `change` listener later than JavaScript does. Once such a listener exists, an element with elements inside is written at once. Programs without one pay nothing. |
| 2026-12-01 | M32: word counting spent a third of its time in `memcpy` and `memcmp` calls for strings of a few units. The hasher puts the last bytes together itself, and strings of up to 16 units are compared in a loop: 34 to 22 ms. |
| 2026-12-01 | M33: going through a string makes an array of its characters first. A string never changes, so this cannot be told from JS going through it, and `...` and `Array.from` come with it. |
| 2026-12-01 | M35: `localeCompare` calls JavaScript, since the result depends on the user's language. The strings go as views of Wasm memory read with `String.fromCharCode.apply`: sorting 100,000 words took 218 ms, against 402 ms through a Rust `String` and 375 ms with a `TextDecoder` (which would also lose unpaired surrogates). |
| 2026-12-01 | M36: exports, the page and `localeCompare` share one runtime library, `__js`, which passes strings as UTF-16 units (`String.fromCharCode.apply` one way, `charCodeAt` into Wasm memory the other) instead of through a Rust `String`. Unpaired surrogates need no special case. DOM benchmarks gained up to 28%. The note of 2026-11 that UTF-16 was slower had measured another way of doing it. |
| 2026-12-01 | Looked at `searchNumbers`, 2x slower than JavaScript: 3 x 10^8 comparisons in 90 ms. Taking eight items without a branch between them gave 89 ms, also with `+simd128`. Only hand-written SIMD would help, which needs `unsafe`. Left as it is. |
| 2026-12-01 | M38 (the author chose this over treating `?` as `| null`): `T | undefined` is its own type, `Option<T>` in Rust like `T | null`, kept apart by the checker. An optional property of an interface is `Option<Option<T>>`, absent or `undefined`, which `console.log` and spread tell apart; a class field is present from the start. Interfaces take `?` only, not a written `| undefined`. Not yet: both `null` and `undefined`, or `undefined` inside a collection (an element's Rust type could not say which to print). |
| 2026-12-01 | M39: `find`, `findLast`, `at`, `map.get` and `?.` give `T \| undefined` anywhere, replacing the rule that they stand only before `??`. Where the answer may be `null` or `undefined` (items or values that may be `null`), the checker still requires a place that treats both alike. This also closes cases the old rule let through, such as comparing a `?.` chain with a property that may be `null`. |
| 2026-12-01 | Stack check fix (found on Linux x86-64): the engine's limit could cut off the report of "recursion is too deep", after which the same instance trapped with no report. `__stack_check` now asks for a fresh instance before it panics. Over a range of `--stack-size` values, silent traps went from 80 to 0. Doing the same at the start of the panic hook changed nothing for other errors (the call is cut off before the hook runs), so it was not kept. |
| 2026-12-01 | M40: exports pass `T \| null` and `T \| undefined` for numbers, booleans and strings as `JsValue`, since wasm-bindgen's `Option` takes both kinds of empty and returns only `undefined`. The author chose to stop on the kind of empty the type does not name, as on any other wrong value. TypeScript types are given by attributes. A plain parameter with a default value still takes `null` as left out, as since M25. |
| 2026-12-01 | M41: `import` between files. The author chose: paths with or without `.ts`; a type must be imported with `import type` (Node 24 fails on a plain import of one); and, for now, no two files may declare the same name at the top level. The frontend joins all files into one program and one Rust file, so the checker and code generator barely change. Lines are numbered through all the files, so a line number alone still names a place. Only the built file exports to JavaScript. As in Node, a file runs after what it imports, `import type` does not run a file but `import { type X }` does, and a file imported only for types is checked but never run. A circle of runtime imports is an error (JavaScript allows it, with variables that may be unset). A function that some file imports under another name is written `self::name`, so that a local variable cannot hide it. |
| 2026-12-01 | M42: two files may declare the same name, as in TypeScript. A name stays as written unless another file already declares it, and the built file always keeps its names. A repeated one becomes `__m2_name` (2 is the number of its file) throughout the program, so the checker and code generator need no notion of files. One table gives back the written names to `console.log` and to error messages, which add `import("file.ts").` only where a message means two declarations by one name. Generated files with repeated names allow `non_camel_case_types`. Not chosen: a Rust `mod` for each file, which needs visibility rules and imports in the generated code for the same result. |
| 2026-12-01 | M43: exports take and return arrays of numbers, `i32`, booleans and strings. The author chose to follow how JavaScript handles arrays: plain `number[]` is allowed and the caller sees the changes. The call works on a copy, written back when it ends if anything differs; a returned parameter is the caller's own array, and one array passed twice is one copy. A copy cannot stay linked after the call, so keeping a lent array, or returning one the program keeps, stops: found by counting the array's handles, which is exact and needs no analysis. Not chosen: copies without writing back (silently unlike JavaScript), only `readonly number[]`, and working on the JavaScript array itself through calls (the same behaviour, far slower). Measured: usually slower than plain JavaScript. |
| 2026-12-01 | M44 (speed; the author chose it over shared memory for now). Measuring showed two causes. (1) The JavaScript that copies arrays asked a view of the Wasm memory for its length on every round, which is slow once the memory has grown: lengths are now read once, Rust no longer makes an extra copy when giving an array back, and a `string[]` crosses in two calls instead of several per string. (2) Reading a top-level `let` looks it up and takes a handle each time: a loop that cannot assign it now reads it once. "Cannot" is decided simply and on the safe side (no calls of the program, no arrow function, no page operation, no assignment to it), and only for variables given their values before anything of the program is called during loading, so that no loop stops that did not stop before. Not done: telling which functions never change an array, which would save the second copy and the comparison. |
| 2026-12-01 | `Float64Array`, copied in one step or sharing memory with JavaScript: put aside by the author, who chose to keep arrays as M44 leaves them. Measured with hand-written Rust, 100,000 numbers: summing took 129-153 µs with one bulk copy and 103-121 µs shared, changing all 94-156 µs and 54-58 µs, against 330-370 µs and 600-920 µs for `number[]` in tsrs. A view of the Wasm memory held by JavaScript is empty after that memory grows. |
| 2026-12-01 | M45: variables may leave out their type, which comes from the first value as in TypeScript (a `const` keeps a literal text, a `let` makes it `string`). The author chose that a whole number gives `number`, never `i32`, also for `.length` and other `i32` values, over giving the variable the value's type: untyped code then never stops for overflow through a variable, at the price of writing `: i32` to get one. The frontend marks such declarations and the checker infers, since only it knows types; codegen is unchanged. Not covered: destructuring, parameters, return types and fields. Measured: a `number` loop counter that indexes an array is about 4 times slower than an `i32` one. |
| 2026-12-01 | M46: a `for` counter that is a `number` is kept as `i64` where it starts whole, only the update moves it, by a whole literal of at most 1024, and nothing else assigns it (arrow functions may read it, each getting a copy). Chosen over `i32`: it needs no proof of an upper bound, never overflows by counting, and measured as fast as a written `: i32`. It differs from a `number` only past 2^53, which takes trillions of rounds. Also integer: positions `i`, `i + k`, `i - k` in `a[...]` and comparisons with whole values. Not covered: `while` loops and steps held in variables. |
| 2026-12-01 | M47: `export const name = (...): T => ...` declares a function, in every file, so it means the same whether the file is built or imported. Not chosen: a variable holding a closure, which could not call itself, take default values or be exported without a second kind of wrapper, and calls through a handle. JavaScript's temporal dead zone is kept: a direct early use is an error, and a function that an earlier value might reach through another checks a flag. Other `export const`s are still not exported to JavaScript, and a `const` without `export` is a variable as before. |
| 2026-12-01 | M48: `readonly T[]` and `ReadonlyArray<T>` are a mark on the array type that only the checker reads; Rust has the same `Array<T>`. A `T[]` may be used as a `readonly T[]` only with exactly the same items: TypeScript also lets the items become more `readonly`, through which a `readonly` array can end up in a `T[][]` and be changed, and the boundary relies on that never happening. An export keeps no second copy for a `readonly` parameter, unless it or a later parameter of the same items is changeable, since they may be one array. Measured: 25-40% less time for number arrays, about 15% for strings. |
| 2026-12-01 | M49: a destructured parameter is lowered to a parameter named `__paramN` and, first in the body, one variable for each name, as M22 does for declarations. So the checker and code generator are unchanged. |
| 2026-12-01 | M50: a `static` field is lowered to a top-level variable `__Class__name`, given its value where the class is written, and a `static` method to a function, so the checker and code generator are unchanged. Errors show `Class.name`. `this` in a static member is refused rather than meaning the class. An early read stops, as for variables; a static method, like `new`, is not stopped when reached early through another function. |
| 2026-12-01 | M51: getters and setters are methods (`area`, `__set_area`), and the checker, which knows the object's type, turns a read or an assignment into a call, so the code generator is unchanged. `a.x += v` gives the setter the checked expression `a.x + v`; because that writes `a` twice, it must be a variable or `this`. TypeScript's inferred getter types are not supported: return types are written, as everywhere. |
| 2026-12-01 | M52: `switch` on a number or `i32` is a Rust `match` with literal patterns, also for `f64`, whose patterns compare as `===`. Cases are literals, so duplicates are found while checking. |
| 2026-12-02 | M53: arrow functions may leave out parameter types, taken from the method called or the function type expected, and the return type, taken from what the place expects or else from the first `return`, by M45's rule (a whole number is a `number`), as is an untyped position or running total of an array callback. An expected `i32[]` or `i32` reaches the callback of `map`, `flatMap` and `reduce`, so typed code keeps `i32`. Not chosen: `i32` for untyped positions (faster, but unlike variables), and inferring from all returns (a union). Declared functions keep written types, since others are checked against them before their bodies. |
| 2026-12-02 | M54: any value is a condition, as in JavaScript, replacing M3's rule that it be a `boolean`, which most TypeScript does not follow. A check narrows away `null`; a failed one proves `null` only where a present value is always true. `&&` and `||` take any types only inside a condition: as values they would give one side, which needs its own typing. Unions of kinds wait for `typeof`. |
| 2026-12-02 | M55: `a \|\| b` as a value needs one type for both sides, found as for `? :` after taking `null` off the left; the generated block names the left side `__left` so it is worked out once. `&&` values are left out: their type would join what is false in the left with the right. `_` is an ordinary name, `___` in Rust. `String(x)` is a template literal. |
| 2026-12-02 | M56: array patterns read items by position, so one that is missing stops, as `a[i]` does; with a default it is looked up with `at`. A default means `undefined` only, unlike `??`, so it is refused where the value cannot be `undefined` and where `null` and `undefined` cannot be told apart. A destructuring may leave out its type, taken from the value (M45 had left it out). |
| 2026-12-02 | M57: `!` and `as` are checked when the program runs and stop it, rather than being only believed: a value that is missing would otherwise reach code the checker has proved safe. `as` allows what a declaration of that type would, plus saying that a value is there and that an element is an `<input>`. Other downcasts stay errors. |
| 2026-12-02 | M58: `f?.()` is the same node as other `?.` chains, an application of what was found; its arguments run only then. `performance.now` is an import of the global, declared in the generated file, so programs without the page can use it in Node too. |
| 2026-12-02 | M59: `name(): R` in an interface is a field of a function type, and a method in an object literal an arrow function held by that field. `this` in such a method is refused, since it would have to mean the object. |
| 2026-12-02 | M60: `a[i][j]` and `a[i].x` borrow the item with a closure (`with_item`) instead of cloning its handle, where what runs meanwhile cannot call anything or touch the page. Returning a reference was not chosen: it needs lifetimes and a guard held across the statement. |
| 2026-12-02 | M61: `%` between a value that is whole as written and a whole literal other than zero is an integer remainder, with `-0` restored for a negative left side. This takes back what M46 lost: an `i64` counter was turned into an `f64` for `__rem` to turn back. |
| 2026-12-02 | M62: with several items or a `...`, `push` and `unshift` take an array literal of what is added (`append`, `prepend`), which keeps JavaScript's order of evaluation. Writing one `push` for each item was not chosen: they would run between the arguments. Spread arguments elsewhere stay unsupported. |
| 2026-12-02 | M63: a rest parameter is an ordinary array parameter, and a call gathers the arguments after the fixed ones into an array literal (so `...list` works as in an array). A function value with a rest parameter was not chosen: its type would have to say so. Rest on an exported function was not chosen: JS would pass an array there, not separate values. |
| 2026-12-02 | M64: `Math.max(...list)` and `Math.min(...list)` take one spread list of `number` or `i32`, and are computed by the array itself (`largest`, `smallest`). An empty `i32` list stops, since an `i32` cannot be `-Infinity`. `Record<string, V>` and `Object.keys` were looked at first and not chosen yet: a JS object puts integer-like keys first, so a map in insertion order would differ from Node. |
| 2026-12-02 | M65: the rest of everyday `Math` (`asin`, `acos`, `atan`, `sinh`, `cosh`, `tanh`, `cbrt`, `log2`, `log1p`, `expm1`, `hypot` of two numbers, and the constants) uses Rust's math library like `sin`, with the same last-digit caveat. `hypot` of other than two numbers, `fround`, `clz32` and `imul` were not chosen. |
| 2026-12-02 | M66: `Array.from({ length: n }, (_, i) => item)` is written as the list 0 to `n - 1` followed by `map`, so the callback follows the rules of `map` (its index is a `number`). The first parameter must start with `_`, because JS passes `undefined`. `new Array<T>(n)`, `Array.from({ length: n })` without a callback, and `Array.of` were not chosen. |
| 2026-12-02 | M67: `String.fromCharCode(...)` takes any number of numbers and makes UTF-16 code units, as JS does (modulo 65536). `fromCodePoint` and `String.raw` were not chosen. |
| 2026-12-02 | M68: `Record<string, V>` is its own type (not an alias of `Map`, so `tsc` and tsrs agree on what compiles), kept as a runtime `Map<Str, V>`. `r[k]` is a `V \| undefined` and `r[k] += 1` is refused, since a missing key must not become `NaN`. `Object.keys` and `Object.values` give JS order (array-index keys first) through `object_keys`/`object_values`. Printing a record is refused until the console can print an object. Not chosen: an alias of `Map` (accepts `r.get`, which `tsc` rejects), a stop on a missing key (breaks `r[k] \|\| 0`). |
| 2026-12-02 | Bug fixes after M68. (1) `sort` is now a port of V8's TimSort (`array_timsort.rs`), so a comparison that is not consistent (`NaN` in `a - b`) orders as Node does; checked on 68 arrays up to 4000 items. Not chosen: keeping the plain merge sort, which differed. (2) An exported parameter with a default value takes a `JsValue`: `undefined` gets the default and `null` stops, as for the other types. Not chosen: the default for `null`, which hid a type error. |
| 2026-12-02 | B1: the `Math` functions that differed from V8 in the last digit (`sin`, `cos`, `log`, `log10`, `log1p`, `sinh`, `cosh`, `tanh`, `cbrt`, `hypot`) take V8's own steps, in `rt-core/src/v8_math/`. The argument reduction, `exp` and `expm1` are vendored from the `libm` crate (an fdlibm port), so they do not depend on the math library of the target; `exp(1)` returns `E`, as V8 does. `hypot` is V8's Kahan sum, not a library call. Not chosen: a dependency on `libm` (its `sin`, `log` and `cbrt` are the newer FreeBSD versions, which differ), and keeping Rust's math with a tolerance in the tests. |
| 2026-12-02 | B2: the 41 letters whose case Rust's newer Unicode changes but Node does not stay unchanged (`string_case_exceptions.rs`; the text is split at them, as it is at an unpaired surrogate). Checked first in headless Chrome 158, which agreed with Node on all 41 and with Rust on none, so this follows browsers and not only Node. Not chosen: leaving the difference, or a copy of Node's whole case table. The list must be checked again when Node, Chrome or Rust is upgraded. |
| 2026-12-02 | B3 measured, not fixed. A stop within about 34 frames of the engine's limit on nested calls loses its report, because calling `console.error` needs that much stack; the same loss with a fixed message shows that building the message is not the cost. Reporting from the start of the panic hook was already tried and did nothing. The one fix that would work is a JS wrapper around the exports that catches the error and reads a report stored in Wasm memory, which changes what tsrs ships to the page. Not chosen: a `__stack_check` in number-only recursion (1.5x on `fib`), or making the call after a cut-off call stop, which would turn working calls into failures. |
| 2026-12-02 | B4: a check narrows a top-level `let` (and a `const` global) like a local, by a synthetic id from the top of `usize`, until something that runs the program's code: a call of a function, method or callback, `new`, `?.`, the DOM, the next turn of a loop, or a closure that runs later. In `a && b`, what `a` proved about a global is dropped if `b` may run code. Not chosen: narrowing until the end of the function (unsound: `reset()` in between), or only `const`. Known hole, the same one JS and `tsc` have: a getter or setter that assigns the global is not seen; the use then stops at run time at an `unwrap`. |
| 2026-12-02 | B5: the instance is still replaced after a stop, since a trap leaves the old memory unreliable (no unwinding on `wasm32-unknown-unknown`). The report of a program that has top-level variables, and no page, now ends with `(the top-level variables start again from their first values)`, so the restart is not silent. Not chosen: saving the plain values of globals into JavaScript before the replacement (the arrays, objects and maps would still start again, which gives a state that JS never has, and the snapshot would run in the panic hook, possibly inside a borrow), or stopping the program for good after a stop. |
| 2026-12-02 | B6 measured, not decided. A cycle of objects leaks about 70 bytes per node (4,000 trees of 364 nodes: 1.1 MB to 101 MB); without the back link memory stays flat; visiting a node costs about 10 to 14 ns, so a full trace of 100,000 objects is about 1 ms and of 800,000 about 10 ms. The options: (1) `WeakRef<T>` compiled to `Weak`, which `tsc` accepts and which costs nothing, but the user must mark every back link; (2) trial deletion on the reference counts, which needs a visit function and exact counts everywhere and is the riskiest; (3) mark and sweep between exported calls, from the top-level variables and the page's listeners, which clears the fields of what is not reached so that `Rc` frees it, so a bug shows as a stop and not as damaged memory; (4) leave it. A generational version of (3) needs a write barrier on every pointer store and is not worth it at these heap sizes. No collector can look inside a function value, so a cycle through a closure needs `WeakRef`. |
| 2026-12-02 | B6, chosen with the author: a cycle collector that runs between calls from JavaScript, for the types that can form a cycle. It needs no roots: like CPython's, it starts from each registered object's `Rc` count, subtracts the references that come from other registered objects (and from the arrays and maps between them), and what is left over is held from outside (a variable, a closure, the page), so those and everything they reach stay. The rest only refers to itself, and clearing its fields (`None`, empty arrays and maps) lets `Rc` free it, so a mistake shows as a stop and never as damaged memory. A function value is never looked into, but what it holds keeps a count that nothing explains, so a cycle through a closure stays (needs `WeakRef`) and nothing in use is freed. Fields that cannot be cleared (an object field that is never `null`) keep their cycle. Not chosen: a collector with roots (the page's listeners would all have to be found), and generations (a write barrier on every pointer store, for pauses of about 1 ms per 100,000 objects). Step 1, the runtime (`gc.rs`, `gc_collect.rs`, `gc_containers.rs`), is done and tested on hand-written cycles; the code generator comes next. |
| 2026-12-02 | B6 step 2: the types that can refer to themselves (`in_cycles` of the type graph) are registered when made, and the types that lead to them get `Trace` (and the registered ones `Collect`, which empties their `null`-able, array and map fields); union enums that hold such objects get `Trace` too; `__rt::collect_if_needed` runs after an outermost call (in a page, when `__web::outermost`). The first version cost +180% on `buildTrees`, because every freed object kept its memory pinned by its registry entry; the registry is now cleaned of freed entries each time it doubles, and a full collection runs only when as many registered objects are alive as the last one left (+10% on `buildTrees`, +40% on `walkList`, which allocates 10 million list nodes). Not chosen: a build flag to turn it off (not needed yet), and collecting inside a call, where a `RefCell` could be borrowed. |
| 2026-12-02 | B6 step 3: a page runs the collector in `__web::leave` when the outermost call ends, because listeners and timers do not go through the exported wrappers, which had been the only trigger (found by a browser test: 40 clicks grew memory 40 MB). A page always has `__rt`. What a listener's closure holds has a count that no traced reference explains, so it stays. `Map`, `Set` and `Record` cycles are collected (a test with the collector turned off grew 967 MB). Not chosen: collecting from inside a listener while another call waits for the DOM, where a `RefCell` could be borrowed up the stack. |
| 2026-12-02 | B7: a listener written out as an arrow function in `addEventListener` holds the elements it captures (variables of type `HTMLElement` or `HTMLInputElement` that nothing assigns to) as `WeakElement`, a JavaScript `WeakRef`, and starts its body with `let row = row.upgrade();`; the registration calls `target.keep(&row)`, which pushes the element onto the target element's `__tsrsKept` array in JavaScript. It is sound because the listener only runs on an event of its element, and that element holds what the listener needs. The leak was a cycle through a JavaScript heap slot (`Rc` to `JsValue`) that neither collector sees, so the B6 collector cannot help. A test where only the listener holds an element (not in the page) fails when `keep` does nothing. Not chosen: freeing listeners when an element leaves the page (it can come back), weak handles for every element (an element held only by Rust would vanish), and tracing closures (not possible). Left: `this`, objects, a stored listener, timers. |
| 2026-12-02 | `WeakRef<T>`, written by the user (standard TS, so `tsc` accepts it): `T` is an object, `HTMLElement` or `HTMLInputElement`; `new WeakRef(x)` is `Rc::downgrade` or `downgrade()` (the B7 handle); `deref()` is a `T \| undefined` from `upgrade()` or `try_upgrade()`. It is not a strong edge, so the type graph, the cycle collector's registration and the chain analysis ignore it: a type that only comes back through a `WeakRef` costs nothing. `deref()` is `undefined` as soon as the last strong reference goes, where JavaScript waits for its collector (documented). This closes the two gaps left by B6 (a cycle through a closure) and B7 (an element reached through an object). Not chosen: `WeakRef` of strings or arrays, `FinalizationRegistry`, `WeakMap`. |
| 2026-12-02 | B3 fixed without shipping any JavaScript: the first measurement showed the cost was the hook's own Wasm frames and the standard library's `in_panic_hook` flag, not building the message (and `#[wasm_bindgen(catch)]` did nothing: the `RangeError` comes from Wasm frames, not the JS call). Now the hook stores the line, then the report, before showing it; `__stops::enter` shows what was kept; and a call that starts with `std::thread::panicking()` true (the instance was cut off inside the panic machinery and would be silent for ever) shows the report and throws `this call was not run`, with the reinit already scheduled. Silent stops near the limit: 34 of 61 to 0 (150, 300 and 984 KB). Cost: a call that would have worked after such a cut-off is refused once. Not chosen: a JavaScript wrapper around the exports (changes what the page receives), `__stack_check` in number-only recursion (1.5x on `fib`). Pages are not changed. |
| 2026-12-02 | M69, `Record` keys, started from `type Record<K extends keyof any, T> = { [P in K]: T }` and what `tsc` and JS do (after the author's rule, [[follow-js-ts-behavior]]): `RecordKey` is `String` (also `string \| number`), `Number` or `Fixed(texts)`. A number key becomes its JS text with the conversion templates use (`-0` is `"0"`, `NaN` is `"NaN"`); any record is indexed by a string or a number, and `in` takes either, as in TS. `r.name` is `r["name"]`. `Fixed` keys are `{ [P in "a" \| "b"]: V }`: the literal needs exactly the keys, reads are `V`, `+=` works (the target may not call anything, as it is worked out twice), `delete` is refused (TS2790), the order is the written order. The one difference from TS is `r[k]` of an open record: `V \| undefined`, since JS gives `undefined` and a Rust `V` cannot hold it; `r[k] += 1` there is refused, where JS gives `NaN`. Not chosen: number literal keys (tsrs has no such types), `symbol`, `enum` (not built), a `V` that stops on a missing key (JS returns `undefined`). |
| 2026-12-02 | M69, `Record` finished: `Record<V>` is a Rust type of its own (a handle to a map from text) and no longer a `Map`, so that the console can print it as a plain object in any depth (a `Log` that builds a JS object, with the engine's own key order) and so that `Object.entries` can loop over `object_entries()`. `Object.entries` is only for `for (const [k, v] of ...)`, since its result is an array of tuples. Not chosen: printing at the call site only (a record inside an array or an object would print as a `Map`), and `Object.fromEntries`. |
| 2026-12-02 | M70, `enum`, from what JS and `tsc` do (numeric enums count on from the last value, text enums need a text each, `Color[5]` is a name, `Color.Red` is the number): the checker has `Type::Enum(name)`, and a member, a switch label and an operand are the number or text underneath (the same `i32` or `Str` in Rust, so converting costs nothing). `Color[c]` is a `string` where `c` is a member and a `string \| undefined` for any other number, through a small generated function (later members win for equal values). Tests compare with what `tsc` makes of the file (`"transpile": true` in a cases file), since Node's type stripping refuses enums. One difference from TS: a plain `number` is not assignable to an enum, so a value is always a member and a `switch` can be complete. Not chosen: an enum as an object value (`Object.keys(Color)`), computed members, number assignability. Left for later: enums as `Record` keys, `export enum` and importing one. |
| 2026-12-02 | M70 step 2: `Record<Color, V>` for an enum `Color` is `RecordKey::Enum(name)`: one key for the value of each member (`"0"`, `"5"`, or the texts), all required, read and written with the member (`labels[Color.Red]`) or an enum value; object literals take computed keys that are enum members (`{ [Color.Red]: "r" }`). As in TS the properties are named by the values, so `labels.Red` is an error. Not chosen: names as keys (`"Red"`), which `tsc` does not do. |
| 2026-12-02 | M71: `try`/`catch` and `Error` as a value. A function that can throw (outside any `try` body, or by calling one that does) returns `Result<T, Error>` and calls use `?`; a `try` body is a labelled block that gives `Some(error)` when left by an error, and the `catch` is a `match` on it. Programs with no `try` are written as before. Where a `Result` cannot travel (methods, constructors, arrows, getters, the top level) an uncaught error stops the program as before, with the line of the `throw`. `e` is an `Error` (TS: `unknown`), `RangeError`/`TypeError` are one type with `Error` and told apart by `name`, as `instanceof` does. No `finally`, and no `break`/`continue` out of a `try` body (Rust forbids an unlabelled `break` in a labelled block). Not chosen: letting an error reach the JS caller of an export as a JS exception (a later step), unwinding with `catch_unwind` (Wasm builds abort). |
| 2026-12-02 | Found by writing a larger program: (1) a field without a type takes it from a plain value (a number, text, boolean, or `new Map<..>()`), `0` being a `number`; not chosen: inferring from calls or arrays. (2) `union as Member` looks at the value and stops if it is another member, as `!` does; not chosen: an error, which TS does not give. (3) `string` narrowed by `===`, `||` and `switch` to the texts (`Kind::Text`). (4) `record[key] += v` stops on a missing key (JS would make `NaN`); reading `record[key]` stays `V \| undefined`. (5) `list[i]` where `T \| undefined` is expected gives `undefined` past the end (`Array::lookup`), as JS; elsewhere it still stops. |
| 2026-12-02 | M73: a method that can throw (outside a `try` body, or by calling a thrower) returns `Result<T, Error>`, like a plain function; the set of throwers is keyed by `Class.method` (a call is known by the class of its object, which is always a class: interfaces have no methods). Not chosen: constructors, arrows and getters (a `Result` cannot travel through `new`, callbacks or property reads without more design); they still stop. |
| 2026-12-02 | M74: a parameter property is lowered in the frontend to a field plus `this.x = x;` at the start of the constructor, so the checker and codegen need no change. `protected` and `override` stay errors; `oxc` itself refuses modifiers outside a constructor. Not chosen: a new kind of parameter in the typed tree. |
| 2026-12-02 | M75: `new Map` takes an array literal of two-item array literals, as the typed tree's keys and values in turn, made into `Map::new().set(k, v)...`; the types may come from the first pair, as in TS. Not chosen: a Map from a variable or another map (needs tuple types or an iterator-to-map copy), which is an error that says to write the pairs out. |
| 2026-12-02 | M76: `finally` is a statement of its own around the `try` (`Finally { body, finalizer }`; the `catch` is a `Try` inside the body), so the existing `try` code is unchanged. The body is a labelled block that gives the uncaught error; the finalizer follows it and then the error goes on. A `return` inside copies the finalizers (innermost first) after working out its value, so a `return` in a finalizer wins. `break`/`continue` cannot leave the body, the `catch` or the finalizer (a Rust labelled block forbids it), the same limit as `try`. Not chosen: running the finalizer from a `Drop` guard (it could not change what is returned, and Wasm builds abort rather than unwind). |
| 2026-12-02 | M77: a constructor that can throw returns `Result<Rc<Class>, Error>` (kept in the set of throwers as `Class.new`), and `new` calls it with `?`, as for methods. Not chosen yet: arrow functions and getters, which stop. An arrow would need every function type, array method and stored callback to carry a `Result`, which slows the programs that never throw; a design for that comes first. |
| 2026-12-02 | M78: an export that can throw returns `Result<T, JsValue>`, which wasm-bindgen throws in JS; the exception is made with the class named by the error (`Error`, `RangeError` or `TypeError`) and the message set exactly (UTF-16 kept). The module is not restarted, so top-level variables keep their values, as in JS. Only in programs that have a `try` (without one a `throw` still stops at once: no `Result` anywhere). Not chosen: also giving such a program `Result`s, which would slow code that cannot catch anything. A new `throws` list in the cases files checks name, message and class. |
| 2026-12-03 | M79: Wasm builds use a pool allocator (`#[global_allocator]` in `rt-core/src/pool.rs`, only for `wasm32`): blocks of 256 bytes or less and alignment 16 or less come from free lists, one per 16-byte size class; the rest from `dlmalloc` as before. The first `unsafe` in the runtime, chosen because the allocation cost was the largest part of the slow rows (an object costs 11 ns to make and free with `dlmalloc`, about 3 with this). Measured on the Apple M3 Pro: `addVectors` 67 to 23 ms, `walkList` 140 to 120, `formatNumbers` 68 to 55, `parseLines` 18 to 16, `buildTrees` 63 to 82 (the one loss: freed memory is reused in the order it was freed, not in address order, so a big tree built again and again is walked 20 to 30% slower), no change elsewhere; memory the same (56.1 MB against 56.6 MB on the cycles test). Not chosen: keeping the free addresses in a stack of their own (`buildTrees` 77 ms, but 15% more memory, and the cycles test showed it), coarser size classes (91 ms), `talc` and `rlsf` (see 2026-12-01: general allocators, no faster than the default). An allocator that merges free blocks, or a slab allocator that returns whole empty chunks to a shared list, could win `buildTrees` back; not tried. |
| 2026-12-03 | M80: the cycle collector's registry holds each object's place (`Slot`, a field `__slot` in every type that can be in a cycle), and freeing the object empties the place, which the next object fills; before, a `Weak` entry kept a freed object's memory from being reused until a periodic cleaning, which cost 60 of the 125 ms of `walkList` (measured with the registry switched off: 64 ms). `buildTrees` 82 to 45 ms, `walkList` 120 to 102, memory unchanged (56.1 MB on the cycles test) once a collection takes the registry out for its own work and makes it again packed (without that, the peak grew by 8 MB because the registry kept its largest size). Costs 8 bytes per such object. Not chosen: cleaning the `Weak` list more often (memory still not reused in between), removing the registry for types that cannot form a cycle in practice (not decidable from types). |
| 2026-12-03 | M81: `for (const key in record)` is `for (const key of Object.keys(record))`, for a `Record` only (an `ObjectViewKind::InKeys` with its own message). JS visits an own enumerable property that is added in the loop or removed before it is reached according to the engine; tsrs takes the keys first, which is what `Object.keys` does and what code relies on. Not chosen: `for ... in` over arrays (JS gives index strings; `for ... of` or an index loop says what is meant), over class instances (also visits inherited properties) and over a union. |
| 2026-12-03 | M82: tuples are a type of their own, `Type::Tuple(items)` with two to four items, in Rust a `Tuple<(A, B)>` (`rt-core/src/tuple.rs`): a shared handle with `get_N`/`set_N`, as an array is, so aliasing and mutation behave as in JS. The index must be a number that is written out, since each item has its own type. A tuple literal needs a tuple type from its surroundings (an untyped `[1, "a"]` stays a `number[]` error, as in TS where it would be `(string | number)[]`). Not chosen: a Rust tuple by value (a copy would not see a change through an alias), a synthetic interface per tuple type (types are resolved in an immutable pass), tuples of one or more than four items (one type of the runtime per size), comparing with `===` (arrays cannot be compared either). A cycle through a tuple is not freed, because a tuple cannot be emptied by the collector (no default value); it is traced, so nothing in use is freed. |
| 2026-12-03 | M83: generic functions are copied for each set of types a call works out (monomorphization), in the checker: `Program.generics` holds them, a call is a `GenericCall`, the types come from `<...>` or are found by matching the parameter types with the argument types, and `ast::instance` makes the copy (a visitor over the whole tree that names every kind of expression and statement, so a new one that holds a type cannot be missed). The copy goes in a queue and is checked like any function, named `f__number`. Generated Rust has no generics, so it is as fast as handwritten. Costs: a body is checked once for each set of types and never as written (an uncalled generic is not checked; some errors show up at the call), and each set adds code. Not chosen: Rust generics with traits (bounds for `+`, `Copy`, `Clone` would have to be worked out from the body, and the language would have to say what `T` can do); boxing every value (slower); checking the body once against `T` (needs constraints, which tsrs does not have). An arrow function argument must write its return type, since inferring through a type parameter that is still unknown is a second pass of its own. |
| 2026-12-02 | Two differences between machines, found on Apple silicon with Node 26.13 (the Linux x64 machine had Node 24.14): (1) V8 14 sorts fewer than 8 items by binary insertion alone, with no search for runs, which only shows with a comparison that gives `NaN`; the port follows V8 14 now (Node 24 searched for runs first, so it differs from the old port there). (2) V8 on arm64 fuses multiplications and additions, so JS `sin`, `cos`, `log` and the like differ from x64 in the last digit for about 1 call in 500. The port gives the x64 bits; the test files name such functions under `libm`, which are compared exactly on x64 and to within two steps elsewhere. Not chosen: copying arm64's fusing (Wasm has no fused multiply-add without relaxed SIMD). |
