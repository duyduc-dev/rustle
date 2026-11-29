# rustle (`tsrs`)

A restricted, statically typed, TypeScript-like language that compiles to Rust,
then to Wasm (browser) and later to a native binary (server).

The full plan is in [docs/BRIEF.md](docs/BRIEF.md).

**Status: M5a (closures).** Numbers, `i32`, booleans, strings, arrays,
interfaces, classes, nullable values, functions, closures, branches and loops are
type-checked, compiled, and run in the browser. Next: unions.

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
  interfaces, classes, function types (`(x: number) => string`), `T | null`, and
  `void` as a return type. Annotations are required on parameters, return types
  (of arrow functions too) and variables, including loop counters. The variable of `for ... of` is the one
  exception, since TS does not allow an annotation there.
- Statements: `let`, `const`, assignment (`=`, `+=`, `-=`, `*=`, `/=`, `%=`),
  `++`/`--`, `if`/`else`, `while`, `for`, `for ... of`, `break`, `continue`,
  `return`, blocks, calls.
- Expressions: `+ - * / %`, `< <= > >=`, `=== !==`, `&& || !`, `??`, `null`,
  unary `-`, arrow functions, calls to functions declared in the same file and to
  function values, and `toI32(x)`.
- Strings: literals, template literals, `+`, `+=`, `===`, `!==`, `.length`,
  `s[i]` and `s.slice(start, end)`.
- Arrays: literals, `a[i]` (also assigned to), `.length`, `push`, `pop`, `map`,
  `filter`, `forEach`, `reduce`, `some`, `every`, `findIndex` and `for ... of`.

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
- Not yet: other methods (`sort`, `indexOf`, `join` and so on) and comparing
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

## Closures

```ts
function makeCounter(): () => i32 {
  let count: i32 = 0;
  return (): i32 => {
    count++;
    return count;
  };
}
```

```rust
fn makeCounter() -> Rc<dyn Fn() -> i32> {
    // `count` is changed by the closure, so both share it through a cell.
    let count: Rc<Cell<i32>> = Rc::new(Cell::new(0));
    return {
        // The closure takes its own handle.
        let count = Rc::clone(&count);
        Rc::new(move || -> i32 {
            count.set(count.get() + 1);
            return count.get();
        })
    };
}
```

An arrow function written straight into an array method needs no handle. It stays
an ordinary Rust closure that borrows what it uses:

```ts
return values.map((n: i32): i32 => n * n);
```

```rust
return values.map(|n: i32, _: i32| -> i32 {
    return n * n;
});
```

| TS | Rust | TS comparison |
|---|---|---|
| `(x: number) => number` | `Rc<dyn Fn(f64) -> f64>` | a shared reference to any function of that shape |
| a stored arrow function | `Rc::new(move \|x\| ...)` | `move`: the closure keeps its own copies and handles |
| a captured variable that is never reassigned | copied or cloned into the closure | same behaviour |
| a captured variable that is reassigned | `Rc<Cell<T>>` or `Rc<Field<T>>` | JS closures see the variable, not a snapshot |
| `array.map(x => ...)` | `array.map(\|x, _\| ...)` | the runtime always passes the index |

- Closures behave **as in JS**: changes show on both sides, and each round of a
  `for` loop has its own variable.
- Function types must match exactly. `(x: i32) => i32` is not
  `(x: number) => number`.
- Array methods look at the length once, as in JS. If a callback shortens the
  array, `forEach`, `filter`, `reduce` and `some` end early as JS does, while
  `map` and `findIndex` **stop**: JS would produce holes or pass `undefined`.
- `find` is missing because it returns `undefined`. Use `findIndex`.
- A check cannot narrow a variable that an arrow function assigns, because any
  call might set it back to `null`. Copy it into a `const` first.
- An arrow function cannot call itself. Use a declared function for recursion.
- **Memory leak:** a function stored inside something it captures, such as
  `this.onClick = (): void => { this.count++; }`, is never freed.
- Exported functions cannot take or return functions.
- Not yet: `function` expressions, nested function declarations, generic and
  optional parameters, `sort`.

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

The module keeps working after each of these, with the exception described below:

| Case | What happens |
|---|---|
| Endless recursion over numbers, `i32` and booleans using `+ - * %` | `RangeError` from the JS engine |
| Endless recursion that involves strings, arrays, objects, functions, `/` or `toI32` | `recursion is too deep` with a line, or `RangeError` |
| Pushing to an array until memory runs out | `capacity overflow`, without a line |

The second kind keeps values on a stack inside the Wasm memory. Overflowing that
used to break the module for good, so those functions start with
`__stack_check()`. Functions of the first kind are spared its cost, which was
about 1.5x on `fib`.

JS engines allow only some thousands of nested calls, here as in plain JS.

**Open problem.** When the engine itself ends a call with `RangeError`, tsrs gets
no chance to clean up, and the memory that call held is never freed. Recursive
functions that use memory recover, because their stack check soon fires and
replaces the instance. Recursion over plain numbers does not: in a test that held
4 MB while such a recursion overflowed, the module broke for good after about
1,000 repeats. Reloading the page fixes it.

**Long chains.** Rust frees an object's fields while freeing the object, which
overflowed the stack for a chain of 20,000 links. Types that can refer to
themselves now free their chains without deep recursion, and a chain of a million
works. The same applies to chains of closures that capture each other: without
the runtime's `Captured` wrapper, freeing 10,000 of them overflowed the stack and
could break the module. **Calling** a chain is still limited by the engine, to
between 10,000 and 20,000 links in Node, much as in plain JS. Objects and
functions in a **cycle** are never freed.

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

- Not yet: unions other than `T | null`, `Math.*`, `console.log`, `**`,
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
| `fib(40)` | 608 ms [603-618] | 262 ms [261-265] | Wasm 2.32x faster (see below) |
| `leibnizPi(500000000)` | 418 ms [417-434] | 383 ms [382-385] | Wasm 1.09x faster |
| `sumRemainders(200000000)` | 146 ms [146-149] | 208 ms [207-208] | Wasm 1.42x slower |
| `fibI32(40)` | 606 ms [603-619] | 279 ms [275-350] | Wasm 2.17x faster (see below) |
| `sumRemaindersI32(200000000)` | 147 ms [146-147] | 135 ms [135-140] | Wasm 1.08x faster |
| `sumArray(5000)` | 64 ms [64-71] | 34 ms [34-34] | Wasm 1.91x faster |
| `sieve(5000000)` | 61 ms [55-85] | 24 ms [24-25] | Wasm 2.53x faster |
| `sortNumbers(1000000)` | 80 ms [77-88] | 65 ms [63-66] | Wasm 1.23x faster |
| `multiplyMatrices(300)` | 36 ms [35-58] | 94 ms [92-95] | **Wasm 2.6x slower** |
| `moveParticles(1000)` | 14 ms [13-70] | 18 ms [17-19] | Wasm 1.31x slower |
| `addVectors(10000000)` | 48 ms [46-68] | 70 ms [69-77] | Wasm 1.46x slower |
| `buildTrees(10)` | 43 ms [42-45] | 63 ms [62-64] | Wasm 1.48x slower |
| `walkList(100)` | 47 ms [40-135] | 117 ms [116-122] | **Wasm 2.5x slower** |
| `buildText(10000000)` | 256 ms [218-420] | 80 ms [79-101] | Wasm 3.20x faster |
| `countLetters(2000)` | 20 ms [18-21] | 5 ms [5-5] | Wasm 4.18x faster |
| `formatNumbers(1000000)` | 29 ms [28-30] | 219 ms [216-225] | **Wasm 7.7x slower** |
| `pipeline(100000, 100)` | 144 ms [142-149] | 48 ms [28-61] | Wasm 3.0x faster |
| `sumWithForEach(100000, 200)` | 89 ms [89-158] | 14 ms [14-15] | Wasm 6.25x faster |
| `integrateParabola(50000000)` | 67 ms [64-155] | 36 ms [35-36] | Wasm 1.86x faster |
| `manyClosures(5000000)` | 17 ms [16-18] | 74 ms [72-75] | **Wasm 4.4x slower** |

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
- `i32` is still faster on the `%` loop (135 ms against 208 ms) and gives array
  indexes a shortcut with no float arithmetic. On `fib` it made no useful
  difference.
- Array methods with callbacks do well: arrow functions written in place are
  built into the loop. `pipeline` was 3x faster in the run above and 5x in the
  other.
- **Creating** closures is slow next to V8, which allocates short-lived objects
  very cheaply. Calling one stored in a variable was not a problem in
  `integrateParabola`, though the compiler may be able to see which function it
  is there.
- Arrays of numbers are fast. Arrays inside arrays are not. In a hand-edited
  test, not copying the row handle on each access gained only about 6 ms of 98, so
  the main cause is still unknown.
- Code built around objects is somewhat slower than V8, which is highly tuned
  for them. Linked lists are the worst case. Plain JS varied between the
  two runs (28 ms and 47 ms), so the ratio ranged from 2.5x to 4.4x.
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
examples/           .ts programs, and m1-fib/ (hand-written Rust from M1)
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
