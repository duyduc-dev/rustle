# rustle (`tsrs`)

A restricted, statically typed, TypeScript-like language that compiles to Rust,
then to Wasm (browser) and later to a native binary (server).

The full plan is in [docs/BRIEF.md](docs/BRIEF.md).

**Status: M3 (type checker).** `number`, `i32`, `boolean`, functions, branches
and loops are type-checked, compiled, and run in the browser.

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
- Types: `number`, `i32`, `boolean`, and `void` as a return type. Annotations are
  required on parameters, return types and variables, including loop counters.
- Statements: `let`, `const`, assignment (`=`, `+=`, `-=`, `*=`, `/=`, `%=`),
  `++`/`--`, `if`/`else`, `while`, `for`, `break`, `continue`, `return`, blocks,
  calls.
- Expressions: `+ - * / %`, `< <= > >=`, `=== !==`, `&& || !`, unary `-`, calls
  to functions declared in the same file, and `toI32(x)`.

Anything else is rejected with an error.

## Type errors

All type errors are reported in one run:

```
app.ts:2:7: error: a condition must be a `boolean`, found `number`
  2 |   if (n) {
    |       ^
    = help: compare explicitly, for example `n !== 0`

app.ts:3:9: error: expected `number`, found `boolean`
  3 |     n = true;
    |         ^

app.ts:5:21: error: expected `i32`, found `number`
  5 |   const half: i32 = n / 2;
    |                     ^
    = help: convert with `toI32(...)`, which drops the fraction

3 errors
```

Checks that are stricter than TypeScript:

- A condition must be a `boolean`. There is no truthiness.
- `===` needs two numbers or two booleans.
- A function that returns a value must do so on every path.

Syntax errors, unsupported syntax and unknown names stop at the first one. A
`rustc` error in generated code is a bug in tsrs.

## `i32`

`i32` is a 32-bit signed integer, for speed in integer-heavy code.

```ts
export function sumRemainders(n: i32): number {
  let total: number = 0;
  for (let i: i32 = 0; i < n; i++) {
    total += i % 7;
  }
  return total;
}
```

| Rule | Example |
|---|---|
| A literal takes the type around it | in `i % 7`, the `7` is an `i32` |
| `+ - * %` on two `i32` give an `i32` | `i * 2` |
| `/` always gives a `number`, as in TS | `7 / 2` is `3.5` |
| `i32` becomes `number` automatically | `total += i` |
| `number` to `i32` needs `toI32`, which drops the fraction | `toI32(n / 2)` |

**Same result as JS, or a stop.** The program stops with a runtime error on:

- overflow in `+ - * ++ --` and unary `-`
- `% 0`, and also `-2147483648 % -1`
- `toI32` of `NaN` or of a value that does not fit
- JavaScript passing something that is not an exact `i32` (such as `2.5`) to an
  exported function

Two things to know:

- `i32` has no `-0`. Where JS gives `-0` for an integer result, tsrs gives `0`.
- A stop currently reaches the browser as a bare `RuntimeError: unreachable`,
  without a message or source line. That is planned for M7.

For editors, [types/tsrs.d.ts](types/tsrs.d.ts) declares `i32` and `toI32`
(`tsconfig.json` includes it). TypeScript treats `i32` as `number`, so only tsrs
reports mistakes that mix them. To run a source file in plain Node, use
`node --import ./types/tsrs-runtime.mjs file.ts`. Node does not check overflow.

The generated Rust is in
[tests/snapshots/integers.rs](tests/snapshots/integers.rs). Exported functions
with `i32` parameters get a small wrapper that checks the arguments.

## Known gaps

- Not yet: strings, arrays, objects, classes, `null`, closures, `Math.*`,
  `console.log`, `**`, bitwise operators, `? :`, other integer types.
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
| `fib(40)` | 625 ms [620-663] | 548 ms [545-558] | Wasm 1.14x faster |
| `leibnizPi(500000000)` | 430 ms [428-435] | 393 ms [392-398] | Wasm 1.09x faster |
| `sumRemainders(200000000)` | 151 ms [150-158] | 3057 ms [3044-3083] | **Wasm 20x slower** |
| `fibI32(40)` | 622 ms [618-624] | 361 ms [360-362] | Wasm 1.72x faster |
| `sumRemaindersI32(200000000)` | 151 ms [150-154] | 140 ms [138-144] | Wasm 1.08x faster |

Reproduce with `node bench/bench.mjs`. The code is in
[examples/fib.ts](examples/fib.ts) and [examples/loops.ts](examples/loops.ts).

**What this means.** Compiling to Wasm is not a speed win by itself. V8's
optimizing compiler is very good at simple numeric code.

- With `number`, gains are small, and `%` is a trap: V8 notices whole numbers and
  uses integer remainder, while Wasm has no float remainder instruction, so every
  `%` calls a library routine.
- `i32` removes that penalty, and helped the recursive benchmark the most.
- Fractional values change the picture: in a one-off experiment, JS took 4574 ms
  for `(i + 0.5) % 7`, slower than Wasm's 3060 ms for the whole-number loop.

**Cost of overflow checks.** Measured by rebuilding the same generated code with
checks turned off:

| Benchmark | Checks on (default) | Checks off |
|---|---|---|
| `fibI32(40)` | 368-371 ms | 219-242 ms |
| `sumRemaindersI32(200000000)` | 146-147 ms | 140-143 ms |

So safety is nearly free in the loop and costs roughly 1.5x to 1.7x in the
recursive function.

These numbers are from Node. Other browsers' engines will differ.

## Tests

```sh
cargo test                  # fast: snapshots and error messages
cargo test -- --ignored     # slow: builds Wasm and compares it with plain JS
```

- **Snapshots** (`crates/codegen/tests`): generated Rust must equal
  `tests/snapshots/*.rs`. After an intended change, run
  `UPDATE_SNAPSHOTS=1 cargo test` and review the diff.
- **Errors** (`crates/frontend/tests`, `crates/checker/tests`): rejected source
  and the message shown, plus programs that must be accepted.
- **Run tests** (`crates/cli/tests`): functions in `tests/run/*.ts` and
  `examples/fib.ts` are called in plain JS and in Wasm. Results must be
  identical, and listed `i32` failures must stop.

Checks:

```sh
cargo fmt --all                            # format (like Prettier)
cargo clippy --all-targets -- -D warnings  # lint (like ESLint); warnings fail
```

## Layout

```
Cargo.toml          workspace root (like npm workspaces), no code of its own
crates/frontend/    parse with oxc, reject unsupported syntax, build our AST
crates/checker/     check types, build the typed tree
crates/codegen/     typed tree -> Rust source
crates/cli/         the `tsrs` command
examples/           fib.ts, loops.ts, and m1-fib/ (hand-written Rust from M1)
tests/              snapshots and run tests
bench/              JS vs Wasm benchmark
types/              declarations for editors, and a shim to run files in Node
docs/BRIEF.md       project brief and decisions
```

Each crate keeps its code in its own `src/` folder.

## M1 example

`examples/m1-fib` is `fib` written by hand in Rust, without the compiler:

```sh
wasm-pack build examples/m1-fib --target web
python3 -m http.server 8080 --bind 127.0.0.1 --directory examples/m1-fib
```
