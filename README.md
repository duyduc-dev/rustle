# rustle (`tsrs`)

A restricted, statically typed, TypeScript-like language that compiles to Rust,
then to Wasm (browser) and later to a native binary (server).

The full plan is in [docs/BRIEF.md](docs/BRIEF.md).

**Status: M4b (arrays).** `number`, `i32`, `boolean`, `string`, arrays,
functions, branches and loops are type-checked, compiled, and run in the browser.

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
- Types: `number`, `i32`, `boolean`, `string`, arrays (`T[]` or `Array<T>`), and
  `void` as a return type. Annotations are required on parameters, return types
  and variables, including loop counters. The variable of `for ... of` is the one
  exception, since TS does not allow an annotation there.
- Statements: `let`, `const`, assignment (`=`, `+=`, `-=`, `*=`, `/=`, `%=`),
  `++`/`--`, `if`/`else`, `while`, `for`, `for ... of`, `break`, `continue`,
  `return`, blocks, calls.
- Expressions: `+ - * / %`, `< <= > >=`, `=== !==`, `&& || !`, unary `-`, calls
  to functions declared in the same file, and `toI32(x)`.
- Strings: literals, template literals, `+`, `+=`, `===`, `!==`, `.length`,
  `s[i]` and `s.slice(start, end)`.
- Arrays: literals, `a[i]` (also assigned to), `.length`, `push`, `pop` and
  `for ... of`.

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
- A stop reports its reason and source line. See
  [When a program stops](#when-a-program-stops).

For editors, [types/tsrs.d.ts](types/tsrs.d.ts) declares `i32` and `toI32`, and
types `pop()` as always returning a value (`tsconfig.json` includes it). TypeScript treats `i32` as `number`, so only tsrs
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
- One-character strings, such as `s[i]` and `"a"`, are not allocated on the heap.
- `<` and other ordering of strings is not supported yet, and `slice` is the only
  method.
- Strings are **copied** when they cross between JS and Wasm. Unpaired surrogates
  survive the trip.

## Arrays

```ts
export function indexIsEvaluatedOnce(): string {
  const a: i32[] = [0, 0, 0];
  const calls: i32[] = [];
  a[next(calls)] += 10;
  // ...
}
```

```rust
let a: Array<i32> = Array::from_vec(vec![0, 0, 0]);
let calls: Array<i32> = Array::new();
{
    // The parts are named so that `next` runs once, in the order JS uses.
    let __array = a.clone();
    let __index = next(calls.clone());
    let __old = __array.get(__index);
    __array.set(__index, __old + 10);
}
```

When no part calls a function, `a[i] += v` is simply
`a.set(i, a.get(i) + v)`.

- Arrays are **shared**, as in JS. `Array<T>` wraps `Rc<RefCell<Vec<T>>>`, and
  `a.clone()` copies only a handle to the same items.
- Element types must match exactly: an `i32[]` is not a `number[]`.
- `.length` is an `i32`.
- A bad index, read or written, **stops** the program. JS would return
  `undefined` or grow the array. So does using the value of `pop()` on an empty
  array.
- `for ... of` visits items added during the loop, as in JS.
- Exported functions cannot take or return arrays.
- Not yet: other methods (`map`, `indexOf`, `join` and so on) and comparing
  arrays.

## When a program stops

The reason and source line go to `console.error`, and the JS caller gets a
`WebAssembly.RuntimeError`:

```
tsrs stopped at arrays.ts:322: index 5 is out of range for length 3
```

A stop leaves the Wasm instance's memory in a bad state: before this was handled,
a test module broke after about 2,700 stops. Now the next call gets a **fresh
instance** automatically (`wasm_bindgen::handler::schedule_reinit`), at about
60 µs per stop in a small test module. The line table is in the generated
`src/__stops.rs`.

Running out of stack or memory is only partly handled. What was tested:

| Case | What happens |
|---|---|
| Endless recursion using numbers, or a small array | `RangeError`, no report, and later calls work |
| Endless recursion that builds strings in each call | `memory access out of bounds`, no report, and **every later call fails**: reload the page |
| Pushing to an array until memory runs out | reported as `capacity overflow` without a line, and later calls work |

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

- Not yet: objects, classes, `null`, closures, `Math.*`, `console.log`, `**`,
  bitwise operators, `? :`, other integer types.
- Some names cannot be exported (such as `wasm`, `fetch` or `memory`) because
  they would break the JS loader.
- Very deep recursion overflows the stack in both JS and Wasm. See
  [When a program stops](#when-a-program-stops).

## Performance

Plain JS (the same `.ts` file, run by Node) against the generated Wasm.
Apple M3 Pro, Node 26.13.1, rustc 1.100.0, measured 2026-11-29. Median of 7
runs after 2 warm-up runs, minimum and maximum in brackets. This is the first of
two runs, which agreed closely:

| Benchmark | Plain JS | tsrs Wasm | Result |
|---|---|---|---|
| `fib(40)` | 630 ms [628-639] | 284 ms [273-298] | Wasm 2.22x faster (see below) |
| `leibnizPi(500000000)` | 436 ms [434-452] | 405 ms [398-526] | Wasm 1.08x faster |
| `sumRemainders(200000000)` | 152 ms [150-157] | 3071 ms [3059-3496] | **Wasm 20x slower** |
| `fibI32(40)` | 630 ms [621-646] | 298 ms [291-306] | Wasm 2.11x faster (see below) |
| `sumRemaindersI32(200000000)` | 152 ms [151-153] | 141 ms [140-141] | Wasm 1.08x faster |
| `sumArray(5000)` | 68 ms [67-75] | 38 ms [38-38] | Wasm 1.79x faster |
| `sieve(5000000)` | 71 ms [59-97] | 25 ms [24-25] | Wasm 2.84x faster |
| `sortNumbers(1000000)` | 80 ms [79-84] | 66 ms [65-75] | Wasm 1.22x faster |
| `multiplyMatrices(300)` | 38 ms [37-60] | 96 ms [95-97] | **Wasm 2.5x slower** |
| `buildText(10000000)` | 261 ms [238-391] | 78 ms [77-79] | Wasm 3.36x faster |
| `countLetters(2000)` | 21 ms [19-22] | 5 ms [4-5] | Wasm 4.51x faster |
| `formatNumbers(1000000)` | 29 ms [28-30] | 221 ms [220-222] | **Wasm 7.6x slower** |

Moving a 1,000-character string into Wasm and back costs about 3.7 µs per call.

Reproduce with `node bench/bench.mjs`. The code is in
[examples/](examples/).

**The `fib` speedup is not a better compiler.** Both `fib` results roughly halved
when the stop handler was added. The compiled `fib` function is identical with and
without it, and with V8's basic compiler alone both take about 805 ms. Any Wasm
startup function, even an empty one, has the same effect: V8 optimizes the module
differently. Do not expect it elsewhere.

**What this means.** Compiling to Wasm is not a speed win by itself. V8's
optimizing compiler is very good, and results depend heavily on the code.

- With `number`, gains are small, and `%` is a trap: V8 notices whole numbers and
  uses integer remainder, while Wasm has no float remainder instruction, so every
  `%` calls a library routine.
- `i32` removes that penalty, and gives array indexes a shortcut with no float
  arithmetic.
- Fractional values change the picture: in a one-off experiment, JS took 4574 ms
  for `(i + 0.5) % 7`, slower than Wasm's 3060 ms for the whole-number loop.
- Arrays of numbers are fast. Arrays inside arrays are not. In a hand-edited
  test, not copying the row handle on each access gained only about 6 ms of 98, so
  the main cause is still unknown.
- Formatting numbers as text is much slower. Removing temporary strings did not
  change it, and the cause has not been measured.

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
  identical, and listed failures must stop with the expected message.
- **Runtime library** (`crates/rt-core`): `Str` and `Array` tested natively.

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
