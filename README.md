# rustle (`tsrs`)

A restricted, statically typed, TypeScript-like language that compiles to Rust,
then to Wasm (browser) and later to a native binary (server).

The full plan is in [docs/BRIEF.md](docs/BRIEF.md).

**Status: M4d (`T | null`), which completes the data milestone.** Numbers,
`i32`, booleans, strings, arrays, interfaces, classes, nullable values,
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

- Top level: functions (optionally `export`ed), interfaces, `type` aliases of
  object types, and classes.
- Types: `number`, `i32`, `boolean`, `string`, arrays (`T[]` or `Array<T>`),
  interfaces, classes, `T | null`, and `void` as a return type. Annotations are required on parameters, return types
  and variables, including loop counters. The variable of `for ... of` is the one
  exception, since TS does not allow an annotation there.
- Statements: `let`, `const`, assignment (`=`, `+=`, `-=`, `*=`, `/=`, `%=`),
  `++`/`--`, `if`/`else`, `while`, `for`, `for ... of`, `break`, `continue`,
  `return`, blocks, calls.
- Expressions: `+ - * / %`, `< <= > >=`, `=== !==`, `&& || !`, `??`, `null`,
  unary `-`, calls to functions declared in the same file, and `toI32(x)`.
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

`i32` is an optional 32-bit signed integer type. Plain `number` code is fast in
most cases, so reach for `i32` when a benchmark shows it helps.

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

## Objects and classes

```ts
class Counter {
  private count: number = 0;
  private step: number;

  constructor(step: number) {
    this.step = step;
  }

  increment(): void {
    this.count += this.step;
  }
}
```

```rust
struct Counter {
    count: Cell<f64>,
    step: Cell<f64>,
}

impl Counter {
    fn new(step: f64) -> Rc<Counter> {
        // Each field is held in a local until all of them have a value.
        let __this_count: f64 = 0.0;
        let __this_step: f64 = step;
        let this = Rc::new(Counter { count: Cell::new(__this_count), step: Cell::new(__this_step) });
        return this;
    }

    fn increment(self: &Rc<Self>) {
        self.count.set(self.count.get() + self.step.get());
    }
}
```

An interface becomes the same kind of struct, without the functions.

| TS | Rust |
|---|---|
| an object | `Rc<Name>`, a shared handle |
| a `number`, `i32` or `boolean` field | `Cell<T>` |
| any other field | `Field<T>`, from the runtime library |
| `p.x`, `p.x = v` | `p.x.get()`, `p.x.set(v)` |
| `a === b` | `Rc::ptr_eq(&a, &b)`: the very same object |

- Objects are **shared**, as in JS. Each field has its own cell, so no access can
  clash with another.
- Types match **by name**. Two interfaces with the same properties are different
  types.
- An object literal needs a known type, and must give every property exactly once.
- In a constructor, each field without an initial value must be assigned directly
  in the body (not inside `if` or a loop) before `this` is used for anything
  else.
- `private` and `readonly` are enforced.
- **Memory leak:** objects that refer to each other in a cycle are never freed.
- Exported functions cannot take or return objects, and classes cannot be
  exported.
- Not yet: inheritance, `implements`, `static`, getters and setters, optional
  properties, parameter properties (`constructor(private x: i32)`), methods in
  interfaces and object literals, generics.
- Some type names are taken, such as `Str`, `Rc` and `u8`.

## `T | null`

```ts
function total(head: Node | null): i32 {
  let sum: i32 = 0;
  let current: Node | null = head;
  while (current !== null) {
    sum += current.value;
    current = current.next;
  }
  return sum;
}
```

```rust
fn total(head: Option<Rc<Node>>) -> i32 {
    let mut sum: i32 = 0;
    let mut current: Option<Rc<Node>> = head.clone();
    while current.is_some() {
        // The checker has proved the value is there, so `unwrap` cannot fail.
        sum += current.as_ref().unwrap().value.get();
        current = current.as_ref().unwrap().next.get();
    }
    return sum;
}
```

| TS | Rust |
|---|---|
| `T \| null` | `Option<T>` |
| `null` / a value | `None` / `Some(value)` |
| `x === null`, `x !== null` | `x.is_none()`, `x.is_some()` |
| `x ?? y` | `x.unwrap_or_else(\|\| y)`: `y` runs only if needed |
| a checked variable | `x.as_ref().unwrap()` |

**Narrowing.** After a check, a variable can be used as a `T`:

- in `if` and `else` branches and `while` bodies
- after an `if` that returns, breaks or continues
- on the right of `&&` and `||`
- after assigning it a value that is not `null`

A loop forgets what it knew about variables it assigns, since it may come around
again.

**Only variables and parameters are narrowed.** A property could be set back to
`null` by another handle or any function call, so copy it first:

```ts
const next: Node | null = node.next;
if (next !== null) {
  total += next.value;
}
```

Not supported: `undefined`, `?.`, other unions, and nullable parameters or
results on exported functions.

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

### Running out of stack or memory

None of these leaves the module unusable:

| Case | What happens |
|---|---|
| Endless recursion over numbers, `i32` and booleans using `+ - * %` | `RangeError` from the JS engine |
| Endless recursion that involves strings, arrays, objects, `/` or `toI32` | `recursion is too deep` with a line, or `RangeError` |
| Pushing to an array until memory runs out | `capacity overflow`, without a line |

The second kind keeps values on a stack inside the Wasm memory. Overflowing that
used to break the module for good, so those functions start with
`__stack_check()`. Functions of the first kind are spared its cost, which was
about 1.5x on `fib`.

JS engines allow only some thousands of nested calls, here as in plain JS.

**Long chains.** Rust frees an object's fields while freeing the object, which
overflowed the stack for a chain of 20,000 links. Types that can refer to
themselves now free their chains without deep recursion, and a chain of a million
works. Objects in a **cycle** are still never freed.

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

- Not yet: closures, `Math.*`, `console.log`, `**`,
  bitwise operators, `? :`, other integer types.
- Some names cannot be exported (such as `wasm`, `fetch` or `memory`) because
  they would break the JS loader.
- Very deep recursion overflows the stack in both JS and Wasm. See
  [When a program stops](#when-a-program-stops).

## Performance

Plain JS (the same `.ts` file, run by Node) against the generated Wasm.
Apple M3 Pro, Node 26.13.1, rustc 1.100.0, measured 2026-11-29. Median of 7
runs after 2 warm-up runs, minimum and maximum in brackets. This is the second of
two runs:

| Benchmark | Plain JS | tsrs Wasm | Result |
|---|---|---|---|
| `fib(40)` | 607 ms [605-652] | 268 ms [263-291] | Wasm 2.27x faster (see below) |
| `leibnizPi(500000000)` | 420 ms [418-440] | 384 ms [383-405] | Wasm 1.09x faster |
| `sumRemainders(200000000)` | 146 ms [145-147] | 207 ms [207-273] | Wasm 1.42x slower |
| `fibI32(40)` | 610 ms [605-622] | 288 ms [287-290] | Wasm 2.12x faster (see below) |
| `sumRemaindersI32(200000000)` | 145 ms [145-147] | 136 ms [135-136] | Wasm 1.07x faster |
| `sumArray(5000)` | 64 ms [64-72] | 37 ms [36-37] | Wasm 1.76x faster |
| `sieve(5000000)` | 59 ms [55-91] | 24 ms [24-24] | Wasm 2.49x faster |
| `sortNumbers(1000000)` | 76 ms [75-77] | 63 ms [63-63] | Wasm 1.19x faster |
| `multiplyMatrices(300)` | 36 ms [35-64] | 92 ms [92-92] | **Wasm 2.6x slower** |
| `moveParticles(1000)` | 13 ms [13-65] | 17 ms [17-18] | Wasm 1.30x slower |
| `addVectors(10000000)` | 46 ms [46-48] | 69 ms [68-73] | Wasm 1.49x slower |
| `buildTrees(10)` | 44 ms [42-47] | 62 ms [62-65] | Wasm 1.43x slower |
| `walkList(100)` | 40 ms [39-42] | 119 ms [119-120] | **Wasm 3.0x slower** |
| `buildText(10000000)` | 254 ms [226-370] | 81 ms [79-82] | Wasm 3.13x faster |
| `countLetters(2000)` | 20 ms [18-21] | 4 ms [4-4] | Wasm 4.41x faster |
| `formatNumbers(1000000)` | 27 ms [27-28] | 213 ms [212-214] | **Wasm 7.8x slower** |

Moving a 1,000-character string into Wasm and back costs about 3.6 µs per call.

Reproduce with `node bench/bench.mjs`. The code is in
[examples/](examples/).

**The `fib` speedup is not a better compiler.** Both `fib` results roughly halved
when the stop handler was added. The compiled `fib` function is identical with and
without it, and with V8's basic compiler alone both take about 805 ms. Any Wasm
startup function, even an empty one, has the same effect: V8 optimizes the module
differently. Do not expect it elsewhere.

**What this means.** Compiling to Wasm is not a speed win by itself. V8's
optimizing compiler is very good, and results depend heavily on the code.

- `%` on `number` used to be 20x slower than V8, because Wasm has no float
  remainder instruction and every `%` called a library routine. tsrs now uses the
  integer instruction whenever both values are whole numbers, and the library
  routine otherwise. A side test of that shortcut, 200 million remainders each:

  | Values | Plain JS | Library routine | With shortcut |
  |---|---|---|---|
  | Small whole numbers | 212 ms | 3038 ms | 196 ms |
  | Whole numbers above 2^31 | 6313 ms | 4308 ms | 196 ms |
  | Negative whole numbers | 4138 ms | 2944 ms | 209 ms |
  | Large divisor | 1010 ms | 992 ms | 195 ms |
  | Fractions | 4532 ms | 3173 ms | 3272 ms |

  It gave the same result as JS on all of 10 million tested pairs, including
  `-0`, infinities, `NaN` and values around 2^63.
- `i32` is still faster on the `%` loop (136 ms against 207 ms) and gives array
  indexes a shortcut with no float arithmetic. On `fib` it made no useful
  difference.
- Arrays of numbers are fast. Arrays inside arrays are not. In a hand-edited
  test, not copying the row handle on each access gained only about 6 ms of 98, so
  the main cause is still unknown.
- Code built around objects is somewhat slower than V8, which is highly tuned
  for them. Linked lists are the worst case. Plain JS varied between the
  two runs (28 ms and 40 ms), so the ratio ranged from 3.0x to 4.5x.
- Stack safety has a price. `buildTrees` went from about 51 ms to 63 ms with the
  recursion check and non-recursive freeing. Freeing a plain linked list with a
  generated loop was about 1.6x faster than the general method (110 ms against
  175 ms in a side test).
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
  identical, listed failures must stop with the expected message, and the module
  must keep working after running out of stack.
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
