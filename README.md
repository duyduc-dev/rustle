# rustle (`tsrs`)

A restricted, statically typed, TypeScript-like language that compiles to Rust,
then to Wasm (browser) and later to a native binary (server).

The full plan is in [docs/BRIEF.md](docs/BRIEF.md).

**Status: M2 (functions end to end).** Numbers, booleans, functions, branches and
loops compile and run in the browser. There is no type checker yet (M3).

## One-time setup

You need [rustup](https://rustup.rs), Python 3 (to serve pages), and Node (tests
and benchmark only). Node must be able to run `.ts` files directly; tested with
26.13.

```sh
rustup target add wasm32-unknown-unknown   # Rust standard library for Wasm
brew install wasm-pack                     # or: cargo install wasm-pack --locked
```

## Compile a file

Run from the repository root.

```sh
cargo tsrs build examples/fib.ts
```

`cargo tsrs` is an alias (see `.cargo/config.toml`) that builds the compiler if
needed and runs it. To install a plain `tsrs` command instead:
`cargo install --path crates/cli`.

The command writes a self-contained Rust crate and compiles it with `wasm-pack`:

```
build/fib/
  src/fib.rs     generated Rust (read it!)
  Cargo.toml     generated
  pkg/           fib_bg.wasm, fib.js (loader), fib.d.ts (types)
  index.html     test page with one form per exported function
```

The first build of each file takes longer and needs a network connection.

Then serve the folder and open the page:

```sh
python3 -m http.server 8080 --bind 127.0.0.1 --directory build/fib
open http://127.0.0.1:8080
```

To use the result from your own code:

```js
import init, { fib } from "./pkg/fib.js";
await init();
fib(30); // 832040
```

## Source and generated Rust

From [examples/fib.ts](examples/fib.ts):

```ts
export function sumTo(n: number): number {
  let sum: number = 0;
  for (let i: number = 1; i <= n; i++) {
    sum += i;
  }
  return sum;
}
```

Generated (full file: [tests/snapshots/fib.rs](tests/snapshots/fib.rs)):

```rust
// from fib.ts:8
#[wasm_bindgen]
pub fn sumTo(n: f64) -> f64 {
    // from fib.ts:9
    let mut sum: f64 = 0.0;
    // from fib.ts:10
    {
        let mut i: f64 = 1.0;
        while i <= n {
            // from fib.ts:11
            sum += i;
            // from fib.ts:10
            i += 1.0;
        }
    }
    // from fib.ts:13
    return sum;
}
```

| TS | Rust | Why |
|---|---|---|
| `export function` | `#[wasm_bindgen] pub fn` | callable from JS |
| `number` | `f64` | same 64-bit float as JS |
| `let` / `const` | `let mut` if reassigned, else `let` | Rust variables are immutable by default |
| `===`, `!==` | `==`, `!=` | |
| `i++` | `i += 1.0` | Rust has no `++` |
| `for (...)` | `{ init; while cond { body; update; } }` | Rust has no three-part `for` |
| `continue` in `for` | `break 'body1` (leave a labeled block) | so the update still runs |
| `while (true)`, `for (;;)` | `loop` | |
| a name such as `match` or `type` | `r#match`, `r#type` | Rust keywords |

## Supported language

- Top level: function declarations only, optionally `export`ed.
- Types: `number`, `boolean`, and `void` as a return type. Annotations are
  required on parameters, return types and variables.
- Statements: `let`, `const`, assignment (`=`, `+=`, `-=`, `*=`, `/=`, `%=`),
  `++`/`--`, `if`/`else`, `while`, `for`, `break`, `continue`, `return`, blocks,
  calls.
- Expressions: `+ - * / %`, `< <= > >=`, `=== !==`, `&& || !`, unary `-`, and
  calls to functions declared in the same file.

Anything else is rejected with `file:line:col: error: ...`.

### Known gaps

- **No type checking.** A type mistake (such as `if (x)` where `x` is a number)
  shows up as a `rustc` error in the generated file. Fixed by M3.
- **Only the first error** is reported.
- Not yet: strings, arrays, objects, classes, `null`, closures, `Math.*`,
  `console.log`, `**`, bitwise operators, `? :`.
- Some names cannot be exported (such as `wasm`, `fetch` or `memory`) because
  they would break the JS loader.
- Very deep recursion overflows the stack in both JS and Wasm, but the error
  differs.

## Performance

Plain JS (the same `.ts` file, run by Node) against the generated Wasm.
Apple M3 Pro, Node 26.13.1, rustc 1.100.0, measured 2026-11-29. Median of 7
runs after 2 warm-up runs, minimum and maximum in brackets:

| Benchmark | Plain JS | tsrs Wasm | Result |
|---|---|---|---|
| `fib(40)` | 627 ms [621-633] | 548 ms [543-572] | Wasm 1.14x faster |
| `leibnizPi(500000000)` | 430 ms [428-465] | 397 ms [394-454] | Wasm 1.08x faster |
| `sumRemainders(200000000)` | 154 ms [152-158] | 3068 ms [3044-3162] | **Wasm 20x slower** |

Reproduce with `node bench/bench.mjs`. The loops are in
[examples/loops.ts](examples/loops.ts).

**What this means.** Compiling to Wasm is not a speed win by itself. V8's
optimizing compiler is very good at simple numeric code, and where `%` is
involved it can be far ahead:

- V8 notices that the values in `sumRemainders` are whole numbers and uses
  integer remainder.
- tsrs maps `number` to `f64`. Wasm has no float remainder instruction, so every
  `%` calls a library routine.

A one-off experiment with the same loop supports this explanation:

| Variant | Time |
|---|---|
| JS, whole numbers | 151 ms |
| JS, fractional numbers (`(i + 0.5) % 7`) | 4574 ms |
| Generated Wasm (`f64`) | 3060 ms |
| Hand-written Rust with an `i32` counter | 139 ms |

So explicit integer types (`i32` and friends, already in the brief) are needed
for performance, not just convenience.

These numbers are from Node. Other browsers' engines will differ.

## Tests

```sh
cargo test                  # fast: snapshots and error messages
cargo test -- --ignored     # slow: builds Wasm and compares it with plain JS
```

- **Snapshots** (`crates/codegen/tests`): generated Rust must equal
  `tests/snapshots/*.rs`. After an intended change, run
  `UPDATE_SNAPSHOTS=1 cargo test` and review the diff.
- **Errors** (`crates/frontend/tests`): rejected source and the message shown.
- **Run tests** (`crates/cli/tests`): every function in
  `tests/run/semantics.ts` and `examples/fib.ts` is called in plain JS and in
  Wasm, and the results must be identical.

Checks:

```sh
cargo fmt --all                            # format (like Prettier)
cargo clippy --all-targets -- -D warnings  # lint (like ESLint); warnings fail
```

## Layout

```
Cargo.toml          workspace root (like npm workspaces), no code of its own
crates/frontend/    parse with oxc, reject unsupported syntax, build our AST
crates/codegen/     AST -> Rust source
crates/cli/         the `tsrs` command
examples/           fib.ts, loops.ts, and m1-fib/ (hand-written Rust from M1)
tests/              snapshots and run tests
bench/              JS vs Wasm benchmark
docs/BRIEF.md       project brief and decisions
```

Each crate keeps its code in its own `src/` folder.

## M1 example

`examples/m1-fib` is `fib` written by hand in Rust, without the compiler:

```sh
wasm-pack build examples/m1-fib --target web
python3 -m http.server 8080 --bind 127.0.0.1 --directory examples/m1-fib
```
