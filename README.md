# rustle (`tsrs`)

A restricted, statically typed, TypeScript-like language that compiles to Rust,
then to Wasm (browser) and later to a native binary (server).

The full plan is in [docs/BRIEF.md](docs/BRIEF.md).

**Status: M4a (strings).** `number`, `i32`, `boolean`, `string`, functions,
branches and loops are type-checked, compiled, and run in the browser.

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
- Types: `number`, `i32`, `boolean`, `string`, and `void` as a return type.
  Annotations are required on parameters, return types and variables, including
  loop counters.
- Statements: `let`, `const`, assignment (`=`, `+=`, `-=`, `*=`, `/=`, `%=`),
  `++`/`--`, `if`/`else`, `while`, `for`, `break`, `continue`, `return`, blocks,
  calls.
- Expressions: `+ - * / %`, `< <= > >=`, `=== !==`, `&& || !`, unary `-`, calls
  to functions declared in the same file, and `toI32(x)`.
- Strings: literals, template literals, `+`, `+=`, `===`, `!==`, `.length`,
  `s[i]` and `s.slice(start, end)`.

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

## Strings

Strings are stored as UTF-16, as in JS, so `"😀".length` is `2` and slicing
behaves the same. They cannot be changed in place, and sharing one is cheap.

```ts
export function appendByAssignment(s: string, n: i32): string {
  let out: string = "<";
  for (let i: i32 = 0; i < n; i++) {
    out = out + s + i;
  }
  return out + ">";
}
```

```rust
fn appendByAssignment(s: Str, n: i32) -> Str {
    let mut out: Str = Str::new("<");
    {
        let mut i: i32 = 0;
        while i < n {
            // `out = out + ...` appends in place instead of copying `out`.
            out.append(Str::concat(&[&s, &Str::from(i)]));
            i += 1;
        }
    }
    return Str::concat(&[&out, &Str::new(">")]);
}
```

`Str` comes from the runtime library,
[crates/rt-core/src/lib.rs](crates/rt-core/src/lib.rs), which is copied into every
build that uses strings.

- Numbers and booleans become text only next to a string: `+`, `+=` or `${}`.
  Numbers are written exactly as JS writes them (`1e+21`, `NaN`).
- `s[i]` stops the program if `i` is not a valid position. JS would give
  `undefined`.
- `<` and other ordering of strings is not supported yet, and `slice` is the only
  method.
- Strings are **copied** when they cross between JS and Wasm. Unpaired surrogates
  survive the trip.

## A compiler bug worked around

`rustc` 1.100.0 miscompiles one float pattern: `c * (0.0 / x)` can give `0` when
`x` is zero, although the answer is `NaN`. It comes from LLVM 23
([issue 246503](https://github.com/llvm/llvm-project/issues/246503)), is fixed
upstream, and the fix was not in LLVM 23 releases when checked on 2026-11-29.

tsrs avoids it by writing divisions as `__div(a, b)`, which hides `a` from the
optimizer, whenever neither side is a nonzero literal. On the division-heavy
benchmark the cost was under 1% (392 ms without, 395 ms with). The tests are in
[tests/run/float_division.ts](tests/run/float_division.ts). Remove the workaround
once `rustc` ships a fixed LLVM.

## Known gaps

- Not yet: arrays, objects, classes, `null`, closures, `Math.*`, `console.log`,
  `**`, bitwise operators, `? :`, other integer types.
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
| `fib(40)` | 636 ms [625-667] | 552 ms [546-568] | Wasm 1.15x faster |
| `leibnizPi(500000000)` | 440 ms [432-460] | 413 ms [409-551] | Wasm 1.06x faster |
| `sumRemainders(200000000)` | 156 ms [150-186] | 3078 ms [3049-3149] | **Wasm 20x slower** |
| `fibI32(40)` | 620 ms [618-626] | 361 ms [360-361] | Wasm 1.72x faster |
| `sumRemaindersI32(200000000)` | 151 ms [149-162] | 140 ms [139-140] | Wasm 1.08x faster |
| `buildText(10000000)` | 273 ms [237-392] | 200 ms [198-205] | Wasm 1.37x faster |
| `countLetters(2000)` | 21 ms [19-21] | 338 ms [336-345] | **Wasm 16x slower** |
| `formatNumbers(1000000)` | 28 ms [28-30] | 215 ms [215-225] | **Wasm 7.6x slower** |

Moving a 1,000-character string into Wasm and back costs about 3.8 µs per call.

Reproduce with `node bench/bench.mjs`. The code is in
[examples/](examples/).

**What this means.** Compiling to Wasm is not a speed win by itself. V8's
optimizing compiler is very good at simple numeric code and at strings.

- With `number`, gains are small, and `%` is a trap: V8 notices whole numbers and
  uses integer remainder, while Wasm has no float remainder instruction, so every
  `%` calls a library routine.
- `i32` removes that penalty, and helped the recursive benchmark the most.
- Fractional values change the picture: in a one-off experiment, JS took 4574 ms
  for `(i + 0.5) % 7`, slower than Wasm's 3060 ms for the whole-number loop.
- Appending to a string is fast. **Reading characters is slow**, because each
  `text[i] === "a"` currently allocates two strings: one for `text[i]` and one for
  `"a"`. A hand-edited version of the generated code shows what removing them
  would gain:

  | `countLetters(2000)` variant | Time |
  |---|---|
  | Generated today | 327 ms |
  | Literal `"a"` created once | 138 ms |
  | No allocation at all | 7 ms |
  | Plain JS | 21 ms |

- Formatting numbers is also much slower. It allocates several times per line,
  which is the likely cause but has not been measured.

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
  identical, and listed failures must stop.
- **Runtime library** (`crates/rt-core`): `Str` tested natively.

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
crates/rt-core/     runtime library used by generated code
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
