# rustle (`tsrs`)

A restricted, statically typed, TypeScript-like language that compiles to Rust,
then to Wasm (browser) and later to a native binary (server).

The full plan is in [docs/BRIEF.md](docs/BRIEF.md), and the current state and next
step are in [docs/STATUS.md](docs/STATUS.md).

**Status: M63, rest parameters.** Numbers, `i32`, booleans, strings, arrays,
interfaces, classes, nullable values, unions (of simple types and of objects),
functions, closures, branches, `switch`, loops, page elements, inputs and listeners
are type-checked, compiled, and run in the browser. `tsrs serve` rebuilds and
reloads the page after each change.

## One-time setup

You need [rustup](https://rustup.rs), and for tests and benchmarks only: Node
(able to run `.ts` files directly; tested with 26.13), Python 3 for the
random-program tests, and Google Chrome for the browser tests.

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
build/.cargo-target/   what Cargo compiles, shared by all of build/
```

The first build compiles libraries: it takes about 10 seconds and needs a network
connection. Later builds are much quicker (see [Build times](#build-times)).
`build/` can be deleted at any time.

## Work on a program

```sh
cargo tsrs serve examples/counter.ts     # open http://127.0.0.1:8080
```

`serve` builds the file, serves the page, and after each saved change to it, or to
a file it imports, builds again and reloads the page. A mistake is shown in the terminal, and the page stays as it
was. `--port 0` picks a free port. `cargo tsrs build <file> --watch` (or `cargo tsrs watch <file>`) does the same without
a server.

Both make **quick builds**. `cargo tsrs build --quick` makes one too, and
`--release` makes `serve` or `watch` build fully. Results and stops, with their
line numbers, are the same, though how deep recursion can go may differ. Use a
release build to measure speed.

The server is a small one for your own machine: it listens on `127.0.0.1` only.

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
// Called from JavaScript.
#[wasm_bindgen(js_name = "sumTo")]
pub fn __export_sumTo(n: f64) -> f64 {
    __stops::enter();
    let __result = sumTo(n);
    __stops::leave();
    __result
}

// from fib.ts:8
fn sumTo(n: f64) -> f64 {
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
| `export function` | a function and a `#[wasm_bindgen] pub fn` wrapper | JS calls the wrapper, which notes that a call is under way |
| `number` | `f64` | same 64-bit float as JS |
| `let` / `const` | `let mut` if reassigned, else `let` | Rust variables are immutable by default |
| `===`, `!==` | `==`, `!=` | |
| `i++` | `i += 1.0` | Rust has no `++` |
| `a[i++]`, `x = y = 0` | `{ let __old = i; i += 1.0; __old }` | the same, as a value: see below |
| `for (...)` | `{ init; while cond { body; update; } }` | Rust has no three-part `for` |
| `continue` in `for` | `break 'body1` (leave a labeled block) | so the update still runs |
| `while (true)`, `for (;;)` | `loop` | |
| `switch (x.kind)` | `match x` | no fall-through; see [Object unions](#object-unions-and-switch) |
| a name such as `match` or `type` | `r#match`, `r#type` | Rust keywords |

## Supported language

- Top level: [`import`](#programs-of-more-than-one-file), functions (optionally
  `export`ed, also written [`export const`](#export-const-functions)),
  interfaces, `type` aliases, classes,
  [`const` and `let`](#top-level-variables), and [statements](#statements-at-the-top-level)
  that run when the program loads.
- Types: `number`, `i32`, `boolean`, `string`, arrays (`T[]` or `Array<T>`,
  also [`readonly`](#readonly-arrays)),
  interfaces, classes, function types (`(x: number) => string`), `T | null`,
  [`T | undefined`](#t--undefined) with optional properties and parameters,
  unions of `number`, `i32`, `string` and `boolean`, unions of object types with a
  `kind`, [literal texts](#texts-as-types) (`"on" | "off"`), and `void` as a
  return type. Annotations are required on parameters and return types of
  declared functions and methods; [variables](#variables-without-a-type) and
  [arrow functions](#arrow-functions-without-types) may leave them out.
- Statements: `let`, `const`, assignment (`=`, `+=`, `-=`, `*=`, `/=`, `%=`,
  and the [others](#bit-operators-do-while-and-short-assignments)),
  `++`/`--`, `if`/`else`, `switch` on a `kind`, a string or a [number](#switch-on-a-number), `while`, `do ... while`, `for`,
  `for ... of`, `break`, `continue`, `return`, [`throw`](#throw), blocks, calls.
- Expressions: `+ - * / % **`, `& | ^ ~ << >> >>>`, `< <= > >=`, `=== !==`, `&& || !`, `??`, `? :`,
  `null`, unary `-`, `i++`/`--i`/`x = y` as [values](#assignments-as-values), `typeof x === "..."`, arrow functions, calls to functions
  declared or imported and to function values, `toI32(x)` and
  [`Math`](#math-and--).
- `console.log` and the other [`console` methods](#console).
- Reading and writing numbers: [`Number`, `parseInt`, `toFixed` and
  others](#numbers-and-text).
- [`Map` and `Set`](#map-and-set), and [destructuring](#destructuring) of
  objects and of a map's pairs.
- Strings: literals, template literals, `+`, `+=`, comparisons, `.length`,
  [methods](#string-methods),
  `s[i]` and `s.slice(start, end)`.
- Arrays: literals, `a[i]` (also assigned to), `.length`, `for ... of` and
  [methods](#array-methods).
- The page: elements and inputs, finding (also by selector), creating, appending
  and removing them, their text, attributes, classes, styles and values, and
  listeners for clicks, typing, keys, the focus, the mouse and forms, and timers. See
  [The page](#the-page).

Anything else is rejected with an error.

## Programs of more than one file

```ts
// shapes.ts
export interface Square { side: number }
export function area(square: Square): number {
  return square.side * square.side;
}

// main.ts, the file you build
import { area } from "./shapes.ts";
import type { Square } from "./shapes.ts";

export function run(side: number): number {
  const square: Square = { side };
  return area(square);
}
```

`cargo tsrs build main.ts` reads every file that is imported and joins them into
**one program**, as a bundler does. The Rust is one file, and each comment says
where its code came from:

```rust
// from shapes.ts:2
struct Square {
    side: Cell<f64>,
}

// from shapes.ts:3
fn area(square: Rc<Square>) -> f64 {
    // from shapes.ts:4
    return square.side.get() * square.side.get();
}
```

Rust has modules too (`mod` and `use`, much like TS modules), but the generated
code does not need them: tsrs has already worked out what each name means.

| In TypeScript | In tsrs |
|---|---|
| `export` in the file you build | JavaScript can call the function (see [exports](#exports-that-may-be-empty)) |
| `export` in any other file | only your files see it, so it may take arrays, objects and functions; classes and variables can be exported too |
| `import { a, b as c }` | the same |
| `export { a, b as c }` | the same, as if `export` were written before each declaration (all names of one `const a = 1, b = 2` together). In the file being built, functions and `const` numbers, text and booleans reach JavaScript (no renaming yet); a value of another type (an object, an array) stays inside the program and JavaScript does not see it. Plain JS would export it |
| `export default function f() {}`, `class C`, or `export default name;` in another file | `import any from "./file"` takes it under any name; the file being built cannot export a default to JavaScript yet |
| `import * as lib from "./file"` | `lib.f()`, `new lib.C()`, `lib.value` and the types `lib.T` work; `lib` alone (`const x = lib`, `lib["f"]`) is an error |
| `"./math.ts"` or `"./math"` | both work. Node runs only the first |
| `import { SomeInterface }` | an error: write `import type`, as Node needs |
| `import type { X }` | the other file does not run for it |
| `import { type X }` | the other file does run, as in Node |
| imported `let` | read from its file each time; only that file may assign it |
| the order files run in | the same: each file after the files it imports |

### The same name in two files

As in TypeScript, each file has its own names. With one `helper` in `price.ts` and
another in `weight.ts`, the one Rust file needs two names:

```rust
// from price.ts:1
fn helper(n: f64) -> Str {
    return Str::concat(&[&Str::ascii("$"), &Str::from(n)]);
}

// from weight.ts:1
fn __m2_helper(n: f64) -> Str {
    return Str::concat(&[&Str::from(n), &Str::ascii(" kg")]);
}
```

- A name stays as written unless another file already has it. Then it becomes
  `__m2_helper`, where 2 is the number of the file. No name of yours can start
  with `__`, so nothing clashes.
- The file you build keeps all its names, since JavaScript calls its exports by
  them.
- `console.log` and error messages show your names. Where a message is about two
  types of one name, the second is written `import("weight.ts").Item`, as
  TypeScript does.
- To import two things of one name into a file, rename one:
  `import { format as formatPrice } from "./price.ts"`.

### Not supported yet

- `import "./file"`, `export ... from` and `export * from` (a name must be
  declared in the file that exports it),
  `export default` of a value that is not a name, `import()` and packages from
  `node_modules`. A name that hides a namespace (`function f(lib: number)` with
  `import * as lib`) is an error.
- **A circle of imports**, which JavaScript allows. It is an error unless some
  link of it is `import type`.

For `tsc` to accept paths ending in `.ts`, set `allowImportingTsExtensions`, and
`verbatimModuleSyntax` to have it ask for `import type` as tsrs does (see
`tsconfig.json`).

## `? :`

```ts
const read: i32 = item !== null ? item.value : -1;
```

```rust
let read: i32 = if item.is_some() { item.as_ref().unwrap().value.get() } else { -1 };
```

In Rust `if` is itself a value, so there is no separate operator. What the
condition proves holds in the side it chooses, as in `if`. The two sides need one
type: the same one, `number` for an `i32` beside a `number`, or `T | null`. For
two different types, declare a union: `const v: number | string = ...`.

## `Math` and `**`

`abs`, `min`, `max`, `floor`, `ceil`, `round`, `trunc`, `sign`, `sqrt`, `pow`,
`exp`, `log`, `log10`, `sin`, `cos`, `tan`, `atan2`, `asin`, `acos`, `atan`, `sinh`,
`cosh`, `tanh`, `cbrt`, `log2`, `log1p`, `expm1`, `hypot` (two numbers), `random`,
`PI`, `E`, `LN2`, `LN10`, `LOG2E`, `LOG10E`, `SQRT2`, `SQRT1_2` and `a ** b`.

| TS | Rust | Computed by |
|---|---|---|
| `Math.floor(x)`, `sqrt`, `ceil`, `trunc`, `abs` | `f64::floor(x)` and so on | Wasm, exactly |
| `Math.round`, `sign`, `min`, `max` | `__round(x)` and so on, or `i32::min` | helpers that behave as JS does |
| `Math.sin(x)`, `cos`, `tan`, `exp`, `log`, `log10`, `atan2`, `sinh`, `cbrt`, `hypot` and the rest | `__rt::v8_math::sin(x)`, or `f64::tan(x)` | V8's own steps, ported (see below) |
| `x ** 2`, `x ** 0.5`, also as `Math.pow` | `__square(x)`, `__half_power(x)` | Wasm, exactly |
| other `Math.pow(a, b)` and `a ** b`, `Math.random()` | `js_sys::Math::pow(a, b)` | JavaScript |

- `abs`, `min` and `max` of `i32` values give an `i32`, as `+` does.
  `Math.abs(-2147483648)` stops the program. The others give a `number`.
- **The math functions give the same bits as V8.** V8 uses fdlibm 5.3 (and its own
  `hypot`), while Rust's library has newer versions that differed in the last digit
  for about 1% of `sin` and `cos` results and 8% of `cbrt` results. `sin`, `cos`,
  `log`, `log10`, `log1p`, `sinh`, `cosh`, `tanh`, `cbrt`, `exp`, `expm1` and
  `hypot` are ported into `rt-core/src/v8_math/` (the argument reduction, `exp` and
  `expm1` come from the `libm` crate, which is fdlibm). The others (`tan`, `log2`,
  `atan`, `asin`, `acos`, `atan2`) were measured to be identical. `tests/run/math_exact.ts`
  compares 7,902 calls with Node bit for bit. This is V8's behavior: another
  engine's math library may differ from it.
- The shortcuts apply when the exponent is written as `2` or `0.5`. On 20 million
  inputs each, they gave the very results of `Math.pow`; the same idea for `3` or
  `-1` did not, so those call JavaScript. `__half_power` also calls it for zero
  and negative numbers.
- `**=` works too. The other members of `Math` are not supported.
- **The time:** `Date.now()` is `js_sys::Date::now()`, and `performance.now()`
  calls the browser's or Node's. Nothing else of `Date` or `performance` is
  supported.

Speed, 10 million calls in Node (a small test of each way to compute them):

| Function | Plain JS | Calling JS from Wasm | Rust in Wasm |
|---|---|---|---|
| `sin` | 93 ms | 147 ms | 56 ms |
| `cos`, `tan`, `exp`, `log`, `log10`, `atan2` | 119-177 ms | 132-189 ms | 62-115 ms |
| `pow` | 189 ms | 210 ms | 330 ms |
| `sqrt` | 71 ms | 77 ms | 7 ms |

## Numbers and text

| TS | Rust | Notes |
|---|---|---|
| `Number(text)` | `text.to_number()` | the whole text must be a number; empty text is `0` |
| `Number(flag)` | `f64::from(u8::from(flag))` | |
| `+x` | the same as `Number(x)` | text, a boolean or a number |
| `parseInt(text, radix)`, `parseFloat(text)` | `text.parse_int(radix)`, `text.parse_float()` | the number the text starts with; also as `Number.parseInt` |
| `x.toFixed(digits)` | `Str::to_fixed(x, digits)` | stops if `digits` is not between 0 and 100 |
| `x.toExponential(digits)`, `x.toPrecision(digits)` | `Str::to_exponential(x, digits)`, `Str::to_precision(x, digits)` | digits from the exact value, rounded half up as JS does; stops if `digits` is outside 0 to 100 (1 to 100 for `toPrecision`) |
| `x.toString(radix)` | `Str::to_radix(x, radix)` | stops if `radix` is not between 2 and 36, or if `x` is 2^53 or more and the radix is not 2, 4, 8, 16 or 32 (V8 picks the digits of a huge number by a rule that is not the exact one) |
| `x.toString()` | `Str::from(x)` | also on booleans; no radix |
| `String(x)` | what `` `${x}` `` becomes | numbers, booleans and strings |
| `Number`, `String`, `Boolean` as values: `xs.map(Number)`, `xs.filter(Boolean)` | the arrow `(x) => Number(x)`, its type from where it is used | not as `const f = Number;`, which says no type |
| `isNaN`, `isFinite`, `Number.isNaN`, `Number.isFinite` | `f64::is_nan(x)` and so on | numbers only |
| `Number.isInteger`, `Number.isSafeInteger` | `__is_integer(x)`, `__is_safe_integer(x)` | |
| `Number.MAX_SAFE_INTEGER`, `MIN_SAFE_INTEGER`, `EPSILON` | the numbers themselves | |

```ts
const price: number = Number(input.value);
label.textContent = Number.isNaN(price) ? "not a number" : price.toFixed(2);
```

They give what JavaScript gives: 1.5 million random texts and numbers were
compared. One exception, which JavaScript allows: `parseInt` with a radix other
than 2, 4, 8, 10, 16 or 32, on a value above 2^53, can differ in the last digit,
as it does between browsers on different processors.

Reading numbers is slower than in plain JS: a million rounds of `Number`,
`parseInt` and `parseFloat` took 66 ms against 16 ms. A million `toFixed` calls
took 88 ms against 45 ms.

## `export const` functions

```ts
export const double = (n: number): number => n * 2;
```

```rust
#[wasm_bindgen(js_name = "double")]
pub fn __export_double(n: f64) -> f64 {
    __stops::enter();
    let __result = double(n);
    __stops::leave();
    __result
}

fn double(n: f64) -> f64 {
    return n * 2.0;
}
```

An exported `const` that is given an arrow function **is** a function: it means
the same as `export function double(...)`. So it may call itself and functions
written further down, take [default values](#default-values) and `?`
parameters, and in the file you build it follows the rules of
[exports](#exports-that-may-be-empty).

- The `const` writes no type of its own: the types go on the arrow function, with
  the return type. In the file you build, anything else after `export const` or
  `export let` is rejected. In other files it stays a
  [variable](#top-level-variables), which may hold a function.
- A `const` without `export` is such a variable too, as before. It cannot call
  itself.
- As in JavaScript, the function does not exist before its line: a value above it
  that uses it is an error. One that reaches it through another function
  **stops** the program, where JS throws a `ReferenceError`. To notice this, such
  a function checks a flag on each call; it only needs to where a value above it
  calls something and other code of yours uses it.

## Destructuring at the top level

```ts
const { a: v, b } = { a: 1, b: "x" };
const [first, second] = [10, 20];
```

Each name is a variable of the file, given its value when the program loads, and
functions may use it. Objects, arrays and patterns inside patterns work as inside
functions. It must be `const`: `let { a } = ...` at the top level is an error (write
one `let` for each name).

## `let a = null;` with no type

As in TypeScript, a `let` that starts as `null` or `undefined` takes its type from
what is assigned to it later **in the same scope**:

```ts
let a = null;      // number | null
a = 8;
```

The assignment must say its type by its shape: a number, text or boolean literal,
arithmetic (`n * 2`), a comparison, or a `+` with a text. When two assignments
are of different kinds the variable gets their union (`number | string | null`); when the value is a call or a name, write the type
(`let a: number | null = null;`). An assignment inside another function does not
count: `tsc` reports a use there too. `null` or `undefined` assigned later joins the type
(`let a = null; a = 3; a = undefined;` is `number | null | undefined`). A `let a = null;` that is **never assigned** is
accepted, as in TS: it stays `null`.

## A function that returns nothing

As in TypeScript, a function or method with no `return value` in it is `void`, so
the type may be left out:

```ts
function hello() {
  console.log("hi");
}
```

One that returns a value still needs its type (`function f(): number`): tsrs
does not infer it. Arrow functions follow their own rules (see [Arrow functions
without types](#arrow-functions-without-types)).

## Statements at the top level

A file may have statements among its declarations, as a script does:

```ts
const x = 5;
console.log(x);          // prints 5 when the program loads
```

Calls, assignments, `if`, `for`, `for...of`, `for...in`, `while`, `do...while`, `switch`, `try`, `throw`, labels and blocks
run **in the order written, when the program loads**, together with the initial values of the
variables (they are lowered into the one function that gives those their first values). A file runs
after the files it imports, as in Node. A variable cannot be used before the line that declares it
(an error, where JS has a `ReferenceError`). An uncaught `throw` stops the program with the line of
the `throw`, and loading fails, as it does in JS. A `return` outside a function is refused by the
parser, and `await` stays off with `async`. A program that uses the page runs these statements
before any listener is called.

## `export const` values

As in JavaScript, a `const` of the file you build may be exported, and importing it gives
its value:

```ts
export const version = 5;
export const title: string = "tsrs";
export const debug: boolean = false;
```

```js
import init, { version, title } from "./pkg/app.js";
await init();
console.log(version, title);   // 5 "tsrs"
```

The names are **live bindings that the loader fills in when `init()` has finished**, and
again if the program is restarted after a stop: before that they are `undefined`, so read them
after `await init()`. Only a number, `i32`, text or boolean `const` can be exported; its type
is written, or told by the value (`5`, `"x"`, `true`, `-2.5`, `n * 2`). Not yet: `let` (a
name that changes: export a function that reads it), arrays, objects, and a destructuring. The
name must not be one the loader uses (`wasm`, `Object`...). Between the files of a program, any
`export const` works as before. How: each export is a function `__tsrs_value_name` in the Wasm,
and the build adds `export let name;` to the loader and its types and calls that function after each
start of the program (`cli/src/compile/values.rs`).

## Top-level variables

```ts
const STEP: i32 = 3;
let total: i32 = 0;

export function add(): i32 {
  total += STEP;
  return total;
}
```

```rust
thread_local! {
    static __g_STEP: Global<i32> = const { Global::new() };
    static __g_total: Global<i32> = const { Global::new() };
}

fn __init_globals() {
    __g_STEP.write(3);
    __g_total.write(0);
}

fn add() -> i32 {
    let STEP: i32 = __g_STEP.read();
    __g_total.write(__g_total.read() + STEP);
    return __g_total.read();
}
```

| Rust | Meaning | TS comparison |
|---|---|---|
| `thread_local!` | global variables, one set for each thread; Wasm has one thread | module-level variables |
| `Global<T>` | a runtime type that holds a value, empty until loading gives it one | the temporal dead zone |
| `trait GlobalVariable` | adds `read` and `write` to such a static | |

- Values are given in order when the program is loaded, before any export runs.
  Each may use only the variables above it. A function called from there that
  reaches a later one **stops** the program, where JS throws a `ReferenceError`.
- A function that uses a `const` begins by copying it into a local, so that a
  check can narrow it, as in TS. A `let` is read each time, and a check narrows it
  **until something could change it**: a call of a function, method or callback of
  yours, a `new`, the next turn of a loop, or an arrow function that runs later.
  After that it is `T | null` again, and the error says to copy it into a `const`
  or give a fallback with `??`. `console`, `Math`, and the methods of strings and
  arrays that take no function do not count. A getter or setter that changes a
  `let` is not seen.

  ```ts
  let current: Item | null = null;
  function show(): i32 {
    if (current !== null) {
      const id: i32 = current.id;   // narrowed
      reset();                      // may change `current`
      return id + (current === null ? 1 : 0);
    }
    return 0;
  }
  ```
- A loop that cannot give a `let` another value reads it once, before it starts:
  one that assigns it, calls anything of yours, makes an arrow function or changes
  the page reads it each time. In a loop over an array this was about 4x faster.

  ```rust
  {
      // Read once: the loop cannot give them other values.
      let __once_numbers: Array<f64> = __g_numbers.read();
      let __once_scale: f64 = __g_scale.read();
      {
          let mut i: i32 = 0;
          while i < __once_numbers.length() {
              total += __once_numbers.get(i) * __once_scale;
              i += 1;
          }
      }
  }
  ```
- A class field's first value reads a variable where it uses it, so a check there
  cannot narrow even a `const`.
- A variable needs a value; its [type may be left out](#variables-without-a-type). `var` and destructuring are not
  supported, and the file you build cannot `export` a variable.
- **After a stop** the next call gets a fresh instance, so the variables start
  again from their first values. JavaScript would keep them. The report of a
  program without a page says so:
  `tsrs stopped at a.ts:15: index 9 is out of range for length 3 (the top-level
  variables start again from their first values)`. Saving the variables across the
  stop is not possible: a stop is a Wasm trap with no unwinding, so the old
  memory cannot be trusted, and keeping only some of the variables would leave a
  state that neither JavaScript nor a fresh start would have.

## Bit operators, `do ... while` and short assignments

| TS | Rust | Notes |
|---|---|---|
| `a & b`, `a \| b`, `a ^ b`, `~a` | `a & b`, `a \| b`, `a ^ b`, `!a` | give an `i32` |
| `a << b`, `a >> b` | `__shl(a, b)`, `__shr(a, b)` | only the last five bits of `b` count, as in JS |
| `a >>> b` | `__ushr(a, b)` | gives a `number`, which can exceed an `i32` |
| a `number` beside any of them | `__int32(x)` | the fraction is dropped and the rest wraps around |
| `do ... while` | `loop`, or `while __first \|\| c` | the second form when the body has a `continue` |
| `outer: for (...)`, `break outer;`, `continue outer;` | `'loop1: for ...`, `break 'loop1;`, `continue 'loop1;` | for a loop with an update, `continue outer` leaves the block that holds the body (`break 'body1;`) so that the update still runs |
| `a &= b`, `<<=` and so on, `a \|\|= b`, `a &&= b` | `a = a & b` | variables and their fields only |
| `a ??= b` | `if a.is_none() { a = ... }` | variables and their fields only |

- The comma operator works as a statement (`a++, b--;`) and in the update of a `for`
  (`i++, j--`); as a value, `(a, b)`, it is an error that says so.
- A label names a loop only (`for`, `while`, `do ... while`, `for ... of`, `for ... in`), as in
  `outer: for (...)`; `break outer` and `continue outer` may be written from loops inside it and
  from a `switch` inside it. Not supported: a label on a block, the same label twice around each
  other, a jump to a label from inside a function written in the loop, and (as for any
  `break`) a jump that leaves a `try` body.
- `x | 0` turns a `number` into an `i32` the way JavaScript does: it wraps around
  and never stops, unlike `toI32(x)`.
- In a `do ... while`, a check made before the loop or by its condition does not
  narrow a variable that the body assigns. TypeScript allows more: copy the
  variable into a `const` at the start of the body.
## `?.`

```ts
const name: string = item?.next?.name ?? "none";
document.getElementById("banner")?.remove();
```

```rust
let name: Str = item.clone().and_then(|__it2: Rc<Item>| __it2.next.get()).map(|__it3: Rc<Item>| __it3.name.get()).unwrap_or_else(|| Str::ascii("none"));
if let Some(__it4) = __web::get_element_by_id(&Str::ascii("banner")) {
    __it4.remove();
}
```

`Option::map` runs a closure on the value if there is one, and `and_then` does the
same for a closure that may give nothing: both are the chain stopping early.

The chain gives [`undefined`](#t--undefined) when it stops early, as in JS, so
its result is a `T | undefined`:

```ts
const id: i32 | undefined = items.at(0)?.id;
```

One case is restricted: where what follows the `?.` may itself be `null`, as in
`a?.tag` with `tag: string | null`. See
[`null` or `undefined`](#null-or-undefined). A comparison such as
`a?.ready === true` does not narrow `a`: write `a !== null && a.ready`.

A function that may be missing is called with `?.()`, which does nothing, and
works out no arguments, where there is none:

```ts
watcher.changed?.(value);
```

## `Map` and `Set`

```ts
const counts: Map<string, i32> = new Map<string, i32>();
for (const word of text.split(" ")) {
  counts.set(word, (counts.get(word) ?? 0) + 1);
}
```

```rust
let counts: Map<Str, i32> = Map::<Str, i32>::new();
for word in text.split(&Str::ascii(" ")).iter() {
    counts.set(word.clone(), counts.get(&word).unwrap_or_else(|| 0) + 1);
}
```

| TS | Rust | Notes |
|---|---|---|
| `new Map<K, V>()`, `new Set<T>(items)` | `Map::<K, V>::new()`, `Set::<T>::from_array(&items)` | the types may also come from the annotation or the items |
| `new Map([["a", 1], ["b", 2]])` | `Map::new().set(a, 1.0).set(b, 2.0)` | the pairs must be written out, as an array of two-item arrays; the types may come from the first pair. A repeated key keeps its first place and takes the last value, as in JS |
| `get(k)` | `get(&k)` | gives a `V \| undefined`, an `Option<V>`; see [`null` or `undefined`](#null-or-undefined) |
| `set`, `add`, `has`, `delete`, `clear`, `size` | the same names, `size()` | |
| `forEach(f)` | `for_each` | `f(value)` or `f(value, key)` |
| `a.union(b)`, `intersection`, `difference`, `symmetricDifference` | `union(&b)`, ... | a new set of the same kind, in the order JS gives (`intersection` walks the smaller set) |
| `a.isSubsetOf(b)`, `isSupersetOf`, `isDisjointFrom` | `is_subset_of(&b)`, ... | `b` must be a `Set` of the same items |
| `for (x of set)`, `of map.keys()`, `of map.values()` | `for x in set.iter()` | `keys` and `values` can only be looped over |

- Keys and members are strings, numbers, booleans or objects. They are the same
  where JavaScript finds them the same: `NaN` is itself, `-0` is `0`, and objects
  are compared by identity.
- Entries keep the order they were added in, and a loop behaves as in JS while the
  map changes: it visits what is added and skips what is removed before it gets
  there.
- Pairs are looped over [by destructuring](#destructuring). A `Map` cannot be
  started with entries yet.
- Maps cannot cross to or from JavaScript. Long chains of maps are freed without running out of stack.

## `Record` and `Object.keys`

```ts
const counts: Record<string, i32> = {};
for (const word of text.split(" ")) {
  counts[word] = (counts[word] ?? 0) + 1;
}
for (const word of Object.keys(counts)) { ... }
```

```rust
let counts: Map<Str, i32> = Map::<Str, i32>::new();
for word in counts.object_keys().iter() { ... }
```

A `Record<string, V>` is a `Map<Str, V>` underneath (the same shared handle), but
it is a type of its own, as in TS: it has no `get` or `set`.

| TS | Rust | Notes |
|---|---|---|
| `{}`, `{ a: 1, "b-c": 2 }` | `Map::new().set(..).set(..)` | only where a `Record` is wanted |
| `r[key]` | `get(&key)` | gives a `V \| undefined`, as TS does with `noUncheckedIndexedAccess` |
| `r[key] = v` | `set(key, v)` | `+=` and the like are refused: write `r[k] = (r[k] ?? 0) + 1` |
| `Object.assign({}, a, { b: 1 })` | the same as `{ ...a, b: 1 }` | only with `{}` first (a copy); `Object.assign(target, ...)` would change an existing object, so it is an error: assign the fields |
| `Object.keys(r)`, `Object.values(r)` | `object_keys()`, `object_values()` | in JS order: keys that are array indexes (`"0"`, `"42"`) first, ascending, then the rest as added |

| `for (const key in r)` | `for key in r.object_keys().iter()` | only for a `Record`; the keys are taken before the first turn, so an entry added in the loop is not visited (JS may or may not visit it), and a key deleted before its turn is skipped, as in JS. Inside the loop `r[k]` is a plain value, not `V | undefined` (when `r` and `k` are not assigned in the body); it stops the program if something other than a `delete` in the loop took the key away. The variable is a plain name, with `const` or `let`; `for ... in` over an array gives the indexes as text (`"0"`, `"1"`, ...; take the length when the loop starts), and `Number(i)` turns one back; over a class it is refused |
| `key in r` | `has(&key)` | `r` must be a `Record`; with a call on both sides the key is worked out first |
| `delete r[key];` | `delete(&key)` | only as a statement: JS gives `true` also for a missing key |

- **Keys.** `Record<K, V>` is `{ [P in K]: V }` in TypeScript, and what `K` is decides what
  it is:

  | `K` | What it is | `r[k]` |
  |---|---|---|
  | `string`, `string \| number` | any text key | `V \| undefined` |
  | `number`, `i32` | any number key, kept as text | `V \| undefined` |
  | a union of texts, `Color` with `type Color = "red" \| "green"` | exactly these keys, **all required** | `V` |
  | an enum, `Record<Color, V>` | one key for the value of each member, all required | `V` |

  JavaScript keeps every key as text, so `Record<number, V>` stores `1` as `"1"`, `1.5` as
  `"1.5"` and `-0` as `"0"`, and `Object.keys` gives strings (`string[]`), the whole numbers
  first, in order. As in TS, any record can be indexed with a number as well as a string
  (`r[1]`, `delete r[1]`; a `Record<number, V>` takes no text), `key in r` takes any text
  or number, and `r.name` is `r["name"]` (also `r.name = v`, `delete r.name`).
- **Fixed keys** (`Record<"red" | "green", V>`). The object needs exactly the keys, as in
  TS (a missing one, or an extra, is an error), so `r.red` and `r[color]` are a plain `V`
  and `r.red += 1` works (the target may not call anything, since it is worked out twice).
  `delete` is an error, as in TS, because the keys are fixed. The keys stay in the order the
  object was written, as in JS (`Object.keys`). The key set is part of the type:
  `Record<"a" | "b", V>` is not a `Record<string, V>`.
- **One difference from TS.** For the other records, `r[k]` is a `V | undefined`, where TS says
  `V` (unless `noUncheckedIndexedAccess`): JS gives `undefined` for a missing key and a Rust `V`
  cannot hold it, so a program that `tsc` accepts as `const x: number = r[k]` needs `?? 0` or
  `!` here, and `r[k] += 1` is refused (JS would give `NaN` the first time).
- Not supported: a union of numbers as the key (`1 | 2`, tsrs has no number literal types)
  and `symbol`.
- **`Object.entries(r)`** is a list of `[key, value]` pairs in the order of `Object.keys`: it can be
  looped over with the pair taken apart (`for (const [key, value] of Object.entries(r))`), or used as a
  value (`.map(([k, v]) => ...)`, `.sort(...)`, `.length`). `Record<V>` is a type of its own in Rust, a handle to a map from
  text, and `object_entries_list()` gives the pairs.
- **`console.log(r)`** prints a plain object, as Node does: `{ '10': 3, b: 1, a: 2, 'my-key': 4 }`,
  also when a record is inside an array, another record or an object. The console builds a
  JavaScript object with the keys in the order they were added, and the engine puts the
  whole-number ones first, as for any object.

## Tuples

`readonly [a, b]` is the same tuple: `tsc` refuses a write to it, and tsrs does not check that a second time.

`[number, string]` is a fixed list of two to four items, each of its own type.

```ts
function minMax(values: number[]): [number, number] { ... return [low, high]; }
const [low, high] = minMax(values);
const pairs: [string, number][] = [["a", 1], ["b", 2]];
for (const [name, value] of pairs) { ... }
```

| TypeScript | Rust | Notes |
|---|---|---|
| `[number, string]` | `Tuple<(f64, Str)>` | a handle to the items, as an array is: `const q = p; q[0] = 5` changes `p` too, as in JS |
| `[1, "a"]` | `Tuple::<(f64, Str)>::new(1.0, ..)` | only where a tuple type is wanted (a typed variable, parameter, return or field, a `push`, `Map.set`); an untyped `[1, "a"]` is not a tuple |
| `p[0]`, `p[1] = v`, `p[1] += v` | `p.get_0()`, `p.set_1(v)` | the number must be written out, because each item has its own type; `p[i]` is refused. `+=` is refused when the tuple is worked out by a call |
| `const [a, b] = p` | `p.get_0()`, `p.get_1()` | also in parameters and `for (const [a, b] of pairs)` (two items) |
| `console.log(p)` | | printed as `[ 1, 'a' ]` |

- Tuples of two to four items. Not supported: optional (`[a, b?]`), `...` and named items,
  `p.length` and array methods on a tuple (it is not an array),
  `for (const x of p)`, a `...` in a tuple literal, comparing two tuples with `===` (as for
  arrays), and a tuple in an exported function.
- A tuple is never emptied by the cycle collector, so a cycle of objects that goes through
  a tuple is not freed, as with a closure. The collector does look inside a tuple, so
  nothing in use is freed.

## Generic functions

```ts
function first<T>(items: T[]): T { return items[0]; }
function pair<A, B>(a: A, b: B): [A, B] { return [a, b]; }
function mapItems<T, U>(items: T[], convert: (item: T) => U): U[] { ... }

first([4, 5]);                 // T is number
first(["a"]);                  // T is string: a second copy of the function
mapItems(names, (s: string): number => s.length);
make<number>();                // written out where the arguments cannot tell
```

Rust has generics too, but tsrs does not use them: each set of types a call works out
gets **its own copy of the function**, with those types in place of `T`, named for them
(`first__number`, `first__string`). The copy is then an ordinary function, so the Rust is
as fast as if each had been written by hand, and the program grows by one copy for each
set of types used. (`mapItems__number__string` in the generated file.) The author of C++
templates or of Rust generics will know the idea; it is called *monomorphization*.

- The types come from the `<...>` written at the call, or else from the arguments, as in
  TypeScript: `T[]` against a `string[]` gives `T = string`. A whole number written out
  counts as a `number`. `[]` or `null` alone says nothing, and the other arguments decide.
- An **arrow function** passed to a generic function must write its return type
  (`(s: string): number => s.length`), and its parameter types may come from the others.
- A generic function is checked **once for each set of types**, never as it is written.
  So a mistake that only some types make is reported when a call uses them, and a generic
  function that is never called is not checked at all. TypeScript checks the body once;
  where tsrs accepts less than `tsc`, it says so.
- **Constraints**: `function nameOf<T extends Named>(x: T): string { return x.name; }`. Because
  the body is checked with the real type, it may use whatever `Named` has. What the constraint
  adds is an early error at the call: `type argument `Other` for `T` of `nameOf` does not satisfy
  `Named``. A type satisfies an interface by implementing it or by having all its properties and
  methods, as in TypeScript; `number`, `string` and unions such as `number | string` work too.
  A constraint cannot name another type parameter (`U extends T`). It also works on a class or
  interface (`class Shelf<T extends Named>`, M115): each copy made for some types is checked,
  and one that does not fit is an error at the declaration (a copy does not remember where it
  was asked for) and is not checked further.
- Not supported: defaults (`T = number`), exporting a generic function to
  JavaScript (it has no one type), using one as a value (`const g = first`), default
  values in it, and working out `T` from the type the result goes to
  (`const x: string[] = make()`: write `make<string>()`).
- A generic function may have a rest parameter: `function pipe<T>(x: T, ...fs: ((v: T) => T)[]): T`.
  Each argument that fills it tells what `T` is, as a fixed one does, and `...list` fills it with a whole list.

## Generic classes and interfaces

```ts
class Stack<T> {
  private items: T[] = [];
  push(item: T): void { this.items.push(item); }
  peek(): T | null { ... }
}
interface Pair<A, B> { first: A; second: B; }

const names = new Stack<string>();
const p: Pair<number, string> = { first: 1, second: "x" };
```

The same idea as for generic functions: `Stack<string>` and `Stack<number>` are two classes in
the generated Rust, `Stack__string` and `Stack__number`, each as if written by hand, and
`console.log` still prints `Stack { ... }`. A class may refer to itself (`next: Node<T> | null`),
hold other copies (`Box<Box<number>>`) and be returned by a generic function
(`function wrap<T>(v: T): Box<T>`); each of those asks for the copies it needs.

- `new Box(1)` works out the types as TypeScript does: from the arguments (`new Box(1)` is a
  `Box<number>`, `new Pair(1, "a")` a `Pair<number, string>`), or from the type that is wanted
  (`const s: Stack<number> = new Stack()`, `const b: Box<number[]> = new Box([])`). Where nothing
  says (`new Stack()` with no type around it) it is an error that asks for `new Stack<number>()`.
- Error messages say `Box<number>`, not the made-up name.
- A method may have type parameters of its own (`map<U>(f: (x: T) => U): Box<U>`): each call
  works out `U` from its arguments and asks for a copy of the method (`map__string`) in the
  class. The types may be written at the call (`b.map<string>(...)`, `u.make<number>()`), which
  is the only way where no argument says them. They cannot be worked out from the type wanted
  alone, and are not allowed in a class that others extend or in an abstract
  method.
- A union of objects told apart by `kind` may have generic members:
  `type Result<T> = Ok<T> | Err`. `Result<number>` is the union of `Ok<number>` and `Err`, and
  a generic function can take or give one (`unwrap<T>(r: Result<T>, fallback: T): T`; `T` is
  worked out from the `Ok` member).
- Not supported yet: constraints on an alias, defaults (`T = number`), `static`
  members of a generic class, a generic member in a union with something that has no `kind`
  (`Box<number> | number`; `Box<number> | null` is fine).
- A generic `type` that only names another type is a name with holes in it:
  `type Maybe<T> = T | null`, `type List<T> = T[]`, `type Fn<A, B> = (x: A) => B`,
  `type Boxes<T> = Box<T>[]`. Writing `Maybe<number>` puts `number` in its place at once, so
  nothing is generated for the alias and error messages show the type it stands for
  (`number | null`). An alias may use others, also ones declared later. It takes no
  constraints.
- A class that asks for ever more copies of itself (`class A<T> { next: A<T[]> }`) is an error
  after 200.

## Interfaces that classes implement

```ts
interface Shape { name: string; area(): number; }

class Circle implements Shape {
  name: string = "circle";
  constructor(public r: number) {}
  area(): number { return 3 * this.r * this.r; }
}

const shapes: Shape[] = [new Circle(2), new Square(3)];
for (const s of shapes) console.log(s.name, s.area());
```

A class says `implements Shape` and is then a `Shape` wherever one is wanted: a parameter, a
variable, an array, a field, `Shape | null`. In Rust the interface becomes a **trait** (the
Rust word for "what a type can do"; a TypeScript interface is the closest thing) and a value
of it is an `Rc<dyn Shape>`: a shared handle to some class instance, whose method is found
when it is called. Each class gets an `impl Shape for Circle`. A call through the interface
costs one indirect call, as a virtual call does in other languages.

- The class is checked where it is declared: every property and method of the interface must be
  there with exactly the same type (`class Circle incorrectly implements Shape: ...`).
- TypeScript lets any class with the right shape be used (structural typing); tsrs needs the
  `implements`, because it must know every implementing class to build the trait.
- An object literal can be such an interface too (`const n: Named = { name: "x" }`): it makes a
  small struct of its own that implements the trait. Properties can be read and assigned through
  the interface (`shape.name = "x"`); a method cannot be assigned.
  Optional properties, `...` in the literal, `console.log` of one and an object literal for a
  generic interface are not supported yet.
- **`toString()`**: an object whose class or interface declares `toString(): string` (no
  parameters) turns into the text it gives, in `${p}`, `"a" + p` and `String(p)`, as in JS. One
  without it is still an error, where JS would give `"[object Object]"`.
- A class may implement a **generic interface**: `class Memory<T> implements Repo<T>`, or
  `class Names implements Repo<string>`. Each copy of the interface (`Repo<number>`) is a trait of
  its own, and each copy of the class is told which ones it implements. A class that has not
  got every member with the right types is an error, as for any interface. One thing is not
  supported yet: the first use of such a class inside a generic function (an error says so).
- **`instanceof`**: `a instanceof Dog`, for a value of an interface or a base class (or
  that or `null`) and a class that implements or extends it, is true when the object really is
  a `Dog`, or a class that extends `Dog`, as in JS. In the `if` (and after `&&`, `? :` and an
  early `return` on the opposite check) a variable is a `Dog`: `a.fetch()` is allowed. As for
  `null` checks, only variables narrow (copy `list[i]` into one first), and nothing is learned
  from a false answer. In Rust each trait asked about gets a method that gives the object back
  as `Rc<dyn Any>`, and `downcast::<Dog>()` (Rust's "is it this struct?") does the asking;
  each use of the narrowed variable asks again, which costs one comparison. An interface
  with no class behind it, or a value of a plain class, is an error.
- An error thrown by a method that is called **through the interface** stops the program
  instead of reaching a `catch` (as in arrow functions).
- The cycle collector does not follow a reference held as an interface, so a cycle that goes
  through one is not freed.

## Interfaces that extend interfaces

```ts
interface Named { name: string; }
interface Aged extends Named { age: number; }

function show(n: Named): string { return n.name; }
const a: Aged = { name: "ann", age: 30 };
show(a);                       // an Aged is a Named
```

`extends` gives the child the members of its parents (a member written again must have the
same type) and makes it each of them: in Rust, `trait Aged: Named`, so an `Rc<dyn Aged>` can be
used as an `Rc<dyn Named>`. A class that `implements Aged` is a `Named` too. Several parents
(`extends Left, Right`) work, and so does a diamond (both extend `Base`); a member that two
parents declare **separately** is an error (`interface C gets x from both A and B`), as it
would be ambiguous in Rust. An interface that is a parent or a child works like one that a
class implements, with the limits above. An interface may extend a
generic one, `interface C extends Box<number>`, and a generic one may extend, `interface N<T> extends Box<T>`: the members of
the parent are copied with its types filled in. Such a child is **not** also a `Box<number>`, so it cannot be passed where one
is wanted; a generic parent is no type of its own. Not supported yet: an interface with a `kind` that takes part in
`extends`.

## JSON

```ts
interface Point { x: number; y: number; }
const p: Point = { x: 1, y: 2 };
JSON.stringify(p);            // '{"x":1,"y":2}'
JSON.stringify(p, null, 2);   // the same, over several lines, indented by 2
```

`JSON.stringify` gives the same text as JavaScript, because it is JavaScript's own: the value
is copied into a JavaScript value, as `console.log` does (so it needs the browser or Node),
and the host's `JSON.stringify` writes it. That is why `NaN` and `Infinity` are `null`, a
property that is not there (`note?: string`) is left out, a `Map` or a `Set` is `{}`, and a
getter is not written, as in JS. Private fields are written, as in JS.

- The value may be a number, text, boolean, array, tuple, object, class instance, `Record`, a
  union of them, or `null`. A value that may be `undefined` is an error (JS answers `undefined`
  there, not text): give it a fallback with `??`. So is a function (JS leaves it out), a
  `WeakRef`, an `Error`, and a value of an interface that classes implement.
- The second argument must be `null` (no replacer function or list) and the third a number
  (no text indent); with any other count the call is an error.
- A value that contains itself stops the program, where JS throws a `TypeError`.

### Object types written inline

```ts
function parse(line: string): { name: string; qty: number } | null { ... }
interface Order { customer: { name: string; vip: boolean }; items: { sku: string }[] }
type Shape = { kind: "circle"; r: number } | { kind: "square"; side: number };
```

An object type can be written where it is used, in parameters, results, fields, variables,
`as`, arrow functions and unions. Each becomes an interface of a made-up name (`__Obj1`);
two written alike (spaces and `,` or `;` do not count) are the same type, so a value can
pass from one place to the other. Errors show the type as written. Written in another order
it is another type, and inside a generic declaration it cannot name that declaration's type
parameters yet.

### `Partial`, `Required`, `Readonly`, `Pick` and `Omit`

```ts
function apply(user: User, changes: Partial<User>): User { ... }
const summary: Pick<User, "id" | "name"> = { id: 1, name: "ann" };
const rest: Omit<User, "email"> = { id: 2, name: "bo", admin: false };
```

Each of these, written on an interface or an object type (an inline one, or another of
these), becomes an interface of a made-up name (`__Derived1`) with the members it describes:
`Partial` makes every member optional (`T | undefined`), `Required` takes that away,
`Readonly` makes them read-only, `Pick` keeps the names listed and `Omit` leaves them out. Errors
show the type as written (`Partial<User>`). Two written alike in one file are one type.
Not yet: a class or a generic type as the base, `Record`'s cousins such as `Extract`,
and a value of the full type where its `Partial` is wanted (`apply(user, user)`): that would
have to copy the object, so it is an error.

### Assignments as values

```ts
total += values[i++];            // i is read, then increased
const id = this.next++;          // the field is read, then increased
a = b = 7;                       // b is assigned 7, and a gets the value
while (i++ < 4) { ... }
```

`i++`, `i--`, `++i`, `--i`, `x = y` and `x += y` work as values on a variable, a global, or a
field of a variable or of `this`. Each becomes a Rust block that does the assignment and then
gives the value (`{ let __old = i; i += 1.0; __old }`), so the order is JavaScript's. Not
supported as values: an element (`a[i]++`, `a[i] = v`) and a field of another expression
(`f().n++`): the place would be evaluated twice. As statements they all work.

### Regular expressions

```ts
const word = /^[a-z]+\d*$/i;                  // or new RegExp(pattern, "i")
word.test(text);                              // boolean
text.replace(/o/g, "0");  text.replaceAll(/a/g, "b");  text.split(/\s*,\s*/);
text.match(/\d+/g);   // string[] | null      text.search(/b+/);   // i32, -1 if none
const re = /(\w+)=(\d+)/g;
let m = re.exec(text);                        // string[] | null: the match, then its groups
while (m !== null) { use(m[1], m[2]); m = re.exec(text); }
for (const found of text.matchAll(/\d+/g)) { use(found[0]); }   // string[][]; needs `g`
```

The host's own `RegExp` does the work, so flags, groups (`$1`, `$<name>`, `$&`), lookbehind and
the `g` state (`lastIndex`) are JavaScript's. A `RegExp` is a reference, as in JS: a copy
shares the same `lastIndex`. Differences: a group that took no part in `match` is `""` here
(JS: `undefined`); a bad pattern from `new RegExp(text)` stops the program (JS throws a
`SyntaxError` that `try` could catch). `exec` and `matchAll` give the same lists as `match`, so
`RegExpExecArray` and `RegExpMatchArray` are `string[]`; `matchAll` is a list, not an iterator,
and a regular expression without `g` stops the program. Not yet: `m.index`, `m.input`, named
`m.groups`, printing a `RegExp` and comparing two with `===`.
`r.source`, `r.flags`, `r.global`, `ignoreCase`, `multiline`, `sticky`, `unicode`, `dotAll`, `hasIndices` and
`r.lastIndex` can be read, and are the engine's own answers; `r.lastIndex = n` sets where the next
`test` or `exec` of a `g` or `y` expression starts (`+=` is refused). A function as the replacement
takes the match only.

### `Date`

```ts
const now = Date.now();                       // number, milliseconds
const d = new Date(1700000000123);            // or new Date(), new Date("2024-02-29T12:34:56Z"),
                                              // new Date(2024, 1, 29, 12, 34, 56, 789)
d.getTime();  d.getFullYear();  d.getUTCMonth();  d.getDay();  d.toISOString();
d.setUTCDate(d.getUTCDate() + 30);            // rolls over into the next month, as in JS
```

The host's own `Date` does the work, so parsing, time zones and calendar rules are JavaScript's.
A `Date` is a reference, as in JS. Offered: `getTime`, `valueOf`, `getFullYear`, `getMonth`,
`getDate`, `getDay`, `getHours`, `getMinutes`, `getSeconds`, `getMilliseconds`, their `getUTC...`
forms, `getTimezoneOffset`, `toISOString`, and the setters: `setTime`, `setFullYear(y, m?, d?)`,
`setMonth(m, d?)`, `setDate`, `setHours(h, m?, s?, ms?)`, `setMinutes`, `setSeconds`,
`setMilliseconds` and their `setUTC...` forms. `new Date(year, month, day?, hours?, minutes?,
seconds?, ms?)` reads the parts in the local time zone, as JS does (a year from 0 to 99 is
1900 to 1999, and a part out of range rolls over). A setter changes the date (a reference, so every
name for it sees that) and gives the new time, `NaN` for an invalid date; every argument is a
`number`. `Date.UTC(year, month?, ...)` (one to seven numbers) and `Date.parse(text)` give a
time in milliseconds, `NaN` for a text that is no date. A date gives text with `toString`,
`toDateString`, `toTimeString`, `toUTCString`, `toLocaleString`, `toLocaleDateString` and
`toLocaleTimeString` (each of the last three takes a locale such as `"en-US"`, no options
object), and `${date}` or `"at " + date` is its `toString`. The host does the formatting, so the
text is JavaScript's own, also for an invalid date (`"Invalid Date"`). Two dates compare with
`<`, `<=`, `>` and `>=` by their time (`NaN`, so false, for an invalid one). `console.log(date)`
prints it as the host does (`2023-11-14T22:13:20.123Z` in Node, `Invalid Date` for an invalid one),
alone or inside arrays, objects and maps, and `JSON.stringify` gives its ISO text (`null` for an
invalid date). `===` and `!==` between two dates ask if they are the same date, as in JS (two dates of the
same time are not equal: compare `getTime()`). Not yet: `toJSON` (JS gives `null` for an invalid
date, which its type does not say), the options object of the locale methods.
An invalid date gives `NaN` from the getters; `toISOString` on it stops the program (JS throws).

### `JSON.parse`

```ts
interface Item { name: string; qty: i32; note?: string; owner: Owner | null; }
const items: Item[] = JSON.parse(text);          // the type says what to make
const n = JSON.parse(text) as Config;             // `as` works too
function load(text: string): Config { return JSON.parse(text); }
```

In TypeScript `JSON.parse` gives `any`, which fits anything. Rust needs a real type, so tsrs
needs to be told which: the declared type of the variable, the return type, the parameter, or
`as T`. Without one it is an error (`const x = JSON.parse(s)`). The host's own `JSON.parse`
reads the text, and the result is then **checked against the type** and copied into it:

- A text that is not JSON throws a `SyntaxError` with the host's own message, which `try`/`catch`
  can catch (like `throw`, it stops the program in a program with no `try`).
- JSON that is not the type throws a `TypeError` that says where:
  `JSON.parse: expected an `i32`, found 1.5 at $[0].qty`. JavaScript throws nothing here and
  hands over the wrong thing; tsrs cannot.
- What can be made: `number`, `i32` (a whole number in range), `string`, `boolean`, arrays,
  `T | null`, interfaces and object types (with optional `?` properties, which may be left
  out), and `Record<string, V>`. Properties the type does not have are dropped (JS keeps
  them), and the key order is the type's, as in `JSON.stringify` of the result.
- Not yet: classes (JS would give a plain object without the methods, so make an interface),
  interfaces that something `extends` or `implements`, `Map`/`Set`, `T | undefined`, a reviver
  function.
- **Tuples, enums and texts such as `"a" | "b"`**: a tuple must be an array of exactly that many
  items (`expected an array of 2 items, found 3 at $.at`); a text union and an enum must be one
  of their values (`expected "off" or "on", found "maybe" at $.mode`; for a number enum,
  `expected 0 or 1 or 5, found 2 at $.color`). JS accepts anything here, so tsrs is stricter on
  purpose, as it is for every other type.
- **Unions**: objects told apart by `kind` (`type Shape = Circle | Square`) are made by reading
  `kind` first, so an unknown one says `expected `kind` to be "circle" or "square" at $.main.kind`;
  a union of `number`, `string` and `boolean` is told apart by what the value is (`expected a
  number or a string, found a boolean at $.id`); with `null` they work as everywhere else.

## Inheritance

```ts
class Animal {
  constructor(public name: string) {}
  speak(): string { return "..."; }
  describe(): string { return this.name + " says " + this.speak(); }
}
class Dog extends Animal {
  constructor(name: string, public tricks: number) { super(name); }
  speak(): string { return "woof"; }
}
class Puppy extends Dog {
  speak(): string { return super.speak() + "!"; }
}

const pets: Animal[] = [new Animal("a"), new Dog("rex", 2), new Puppy("bit", 1)];
for (const p of pets) console.log(p.describe());   // a says ... / rex says woof / bit says woof!
```

A subclass is its base class, as in TypeScript: a `Dog` goes where an `Animal` is wanted, a
method can be overridden, and `super(...)` and `super.method(...)` work. Rust has no
inheritance, so tsrs does two things:

- **A class gets a copy of what its base has.** `Dog` is one plain Rust struct with the fields
  of `Animal` and `Dog`, and the methods of both (a method written again replaces the copy).
  The constructor of `Dog` starts with the body of the constructor of `Animal`, in place, with
  its parameters made variables (this is what `super(name)` means). So `this.speak()` inside a
  copy of `describe` is the `speak` of the class that was made, which is what JavaScript does.
  `super.speak()` calls the base's method, kept in the copy under a private name.
- **A class that others extend is also an interface.** `Animal` as a type is the interface of
  what the class has that anyone may use, a Rust trait (see "Interfaces that classes
  implement"); `new Animal(...)` makes the class behind it. Every subclass implements it, so a
  value of type `Animal` can be any of them, and a method call on it picks the right one at run
  time.

`protected` means `private` here: only the class and what is copied from it can use it. `override`
is accepted, and checked only in that the class must extend another.

What differs from TypeScript, plainly:

- A method of a class that others extend cannot read a `private` field of another object of
  that class (`other.secret`): through the type `Animal` there is only the interface. Reading
  `this.secret` is fine.
- A subclass method may read a `private` (not `protected`) field of the base: it is a copy,
  so tsrs does not stop it where `tsc` does.
- All field initializers, the base's and the subclass's, run before any constructor code. They
  cannot use `this`, so the order differs from JavaScript's only when an initializer calls a
  function with a side effect.
- The base constructor runs inside the subclass's, so it may not use `this` before all the
  fields of the subclass have a value.
- A class that others extend cannot have public getters or setters, or methods with default
  or rest parameters, yet; `console.log` of a value typed as one is refused as for any interface
  that classes implement. A subclass of a generic class, a generic subclass, and a base with
  `static` members are errors.

**`abstract` classes.** `abstract class Shape { abstract area(): number; describe(): string {
return "" + this.area(); } }` is a base that cannot be made (`new Shape()` is an error) and
whose `abstract` methods every non-abstract subclass must write, with the same types; an
abstract class may extend another and leave some of them to its own subclasses, as in TS. It is
an interface in Rust like any base (`trait Shape`), so `Shape[]` and `Shape | null` work; the
class itself is not written out, because its methods are only ever the copies its subclasses
get.
`abstract x: number;` (and `abstract readonly`) makes every non-abstract subclass declare a field
`x` of the same type, with a value or in its constructor; `shape.x` then works through the
interface. Not yet: abstract getters and setters (an error that says so).

## Destructuring

```ts
const { x, y: height }: Point = point;
const [first, , third = 0, ...others] = items;
for (const [word, count] of counts) { ... }
```

```rust
let __source0: Rc<Point> = Rc::clone(&point);
let x: i32 = __source0.x.get();
let height: i32 = __source0.y.get();
let __source3: Array<i32> = items.clone(); // another handle, not a copy
let first: i32 = __source3.get(0);
let third: i32 = __source3.at(2.0).unwrap_or_else(|| 0);
let others: Array<i32> = __source3.slice_from(3.0);
for (word, count) in counts.entries() { ... }
```

- Objects and arrays can be taken apart into plain names: in a declaration, with
  or without a type, as a parameter, and (objects) as the variable of
  `for ... of`.
- An item that is not there **stops** the program, as `items[5]` does, where
  JavaScript gives `undefined`. With a default, the default is used.
- A **default** applies where the value is `undefined`, as in JavaScript, and is
  worked out only then. So it needs a property that may be `undefined` (`a?: T`)
  or an array item; elsewhere it is an error, as it would never be used. An item
  that may itself be `null` cannot have one.
- `...rest` works in an array pattern: it is a new array of the items left.
- A map's pairs can be looped over, as `of map` or `of map.entries()`, and an
  array's positions with their items, as `of items.entries()`. The position is an
  `i32`.
- Not supported: `...` in an object pattern, nested patterns, and patterns at the top
  level.

### Assigning to an array pattern

```ts
[a, b] = [b, a + b];                 // variables, fields and elements may all be places
[xs[i], xs[j]] = [xs[j], xs[i]];
[count, label] = pair(n);            // from a tuple or an array, too
```

```rust
{
    let __item2: f64 = b;
    let __item3: f64 = a + b;
    a = __item2;
    b = __item3;
}
```

Everything on the right is worked out first, into variables of tsrs's own, and then each
place takes its item, so a swap works. With an array written out, as in the first two lines,
no array is made. From a tuple or an array, each item is read by position, and one that is
not there stops the program (JS gives `undefined`). A hole (`[, b] = pair`) skips an item.
Not supported: `...`, defaults and nested patterns inside the pattern, and its value
(`x = [a, b] = ...`).

### Destructured parameters

```ts
function area({ width, height }: Size): number {
  return width * height;
}

const names = items.map(({ name }: Item): string => name);
```

```rust
fn area(__param2: Rc<Size>) -> f64 {
    let width: f64 = __param2.width.get();
    let height: f64 = __param2.height.get();
    return width * height;
}
```

The argument gets a name of tsrs's own, and each name of the pattern takes its
property as the function starts. This works for functions, arrow functions,
methods and constructors, and the whole parameter may have a default value:
`({ width }: Size = unit)`. The names are variables of the function: assigning
one does not change the object. An exported function cannot take an object yet,
so it cannot destructure a parameter.

## Spread

```ts
const all: i32[] = [...first, 0, ...words.values()];
const moved: Point = { ...point, x: 5 };
```

```rust
let all: Array<i32> = {
    let mut __items = Vec::new();
    __items.extend(first.iter());
    __items.push(0);
    __items.extend(words.values().iter());
    Array::from_vec(__items)
};
```

- In an array literal, `...` takes arrays, sets, strings, and a map's `keys()` or
  `values()`, with items of exactly the array's item type.
- In an object literal, `...` takes an object of the very type being made, and
  what is written after it replaces its properties. A property written before it
  is an error, as in TypeScript. The type must be annotated.
- As in JS, the copy is shallow and each part is read where it stands.
- Not supported: `...` in calls.

## Texts as types

```ts
type Mode = "on" | "off" | "auto";

function next(mode: Mode): Mode {
  switch (mode) {
    case "off":
      return "on";
    case "on":
      return "auto";
    case "auto":
      return "off";
  }
}
```

```rust
fn next(mode: Str) -> Str {
    match mode.which(&["off", "on", "auto"]) {  // the position among these
        0 => { return Str::ascii("on"); }
        1 => { return Str::ascii("auto"); }
        2 => { return Str::ascii("off"); }
        _ => unreachable!(),
    }
}
```

- `keyof T`, for an interface, a class (its public instance properties and methods, constructor
  parameter properties included) or an object type written inline, is the union of the names:
  `keyof Point` is `"x" | "y"`, with those of `extends` added. It is a text type like any other, so
  it works in `switch`, as the key of a `Record` (`Record<keyof Point, number>`) and as a
  parameter. Not yet: `keyof` of `Partial<T>` and the like, of a generic type, `keyof typeof x`,
  and the indexed access `T[keyof T]`.
- A type made of literal texts is an ordinary string when the program runs. The
  compiler checks that only the listed texts go where it is wanted, and that it
  is not compared with any other.
- It can be used wherever a `string` is. The other way, a `string` does not
  become a `Mode`, even after a check such as `s === "on"` (TypeScript allows
  that): write the literal inside the `if`.
- An array of `Mode` is not an array of `string` (TypeScript allows this too).
- A function may end with a `switch` that names every text and returns from each
  case. Unlike TypeScript, an earlier `if` does not shorten that list.
- `switch` also works on a `string`, where only `default` covers the rest. The
  subject must be a variable: copy a property into a `const` first.
- Exported functions may take them: a call from JavaScript with another string
  [stops](#when-a-program-stops).
- **Speed:** a loop that only switches between three short ones runs as fast as in
  JavaScript (26 ms against 28 ms for 20 million steps). It took 102 ms before
  [short strings](#strings) were kept in place.
- Not supported: literal numbers and booleans, and a union as the `kind` of one
  object type.

## Variables without a type

```ts
const text = "abc";
const size = text.length;
let big = size * 1000000000;
```

```rust
let text: Str = Str::ascii("abc");
let size: f64 = f64::from(text.length());
let mut big: f64 = size * 1000000000.0;
```

A variable gets the type of its first value, as in TypeScript, wherever it is
declared: in a function, at the top of a file, or in a `for` loop.

| Value | Type of the variable |
|---|---|
| a whole number, also `.length` or another `i32` | `number`, **never** `i32` |
| `"on"`, for a `const` | `"on"`, so it fits `"on" \| "off"` |
| `"on"`, for a `let` | `string` |
| `[a.length, 2.5]` | `number[]` |
| anything else | the value's type, such as `string[]`, a class or `T \| undefined` |

- **`i32` only when written.** TypeScript sees `i32` as `number`, so a variable
  that writes nothing behaves like JavaScript and never stops for overflow. To
  pass it to an `i32` parameter, declare it: `const n: i32 = text.length;`. An
  array of `i32` stays one: `const copy = [...integers]`.
- `null`, `undefined`, `[]` and `{ ... }` do not say which type is meant: write
  it.
- A destructuring, the parameters and return types of declared functions, and
  fields still need a type. [Arrow functions](#arrow-functions-without-types) may
  leave theirs out.
- A loop counter written `let i = 0` is usually as fast as one with `: i32`:
  see [loop counters](#loop-counters).

### Arrow functions without types

```ts
const names = items.map((item) => item.name);
const total: i32 = items.reduce((sum, item) => sum + item.id, 0);
const twice = (n: number) => n * 2;
```

```rust
let names: Array<Str> = items.map(|item: Rc<Item>, _: i32| -> Str {
    return item.name.get();
});
let total: i32 = items.reduce(|sum: i32, item: Rc<Item>, _: i32| -> i32 {
    return sum + item.id.get();
}, 0);
```

**Parameters** take their types from where the function stands: the items of the
array, map or set whose method is called, or the function type that is expected (a
parameter, a variable, a field or a listener). Where nothing says them, write
them.

**The result** is, in this order: what the function writes; what the place
expects; or what the first `return` gives, by the rule for variables above.

- So a whole number is a `number` unless an `i32` is wanted. `items.map((x) =>
  x.id)` is a `number[]`; with `const ids: i32[] = ...` it is an `i32[]`.
- A position that writes no type, as in `map((item, at) => ...)`, is a `number`.
- The running total of `reduce` has the type the result is wanted as, or else that
  of the first value.
- `items.forEach((x) => out.push(x))` drops the result, as JavaScript does.
- `return null` first says too little: write the return type.
- Declared functions, `export const` functions and methods still write their
  types.

### Loop counters

```ts
for (let i = 1; i < prices.length; i++) {
  total += prices[i] - prices[i - 1] + i;
}
```

```rust
let mut i: i64 = 1;
while i < i64::from(prices.length()) {
    total += prices.get(i) - prices.get(i - 1) + (i as f64);
    i += 1;
}
```

`i` is still a `number` in your program, but where tsrs can see that it only ever
holds whole numbers, Rust keeps it as an `i64`, a 64-bit integer. Indexing then
needs no check that it is whole. `(i as f64)` converts it where a `number` is
needed. `i % 7`, with a whole number written out other than zero, is computed on
integers too (`__whole_rem(i, 7)`). This happens where all of these hold:

- the loop declares one variable, which starts as a whole number: a literal such
  as `0`, an `i32` such as `items.length`, or another such counter, perhaps plus
  or minus a literal;
- the loop ends each round with `++`, `--`, `+=` or `-=` and a whole literal of at
  most 1024;
- nothing else assigns it, in the loop body or in an arrow function.

Other loops, and `while` loops, keep a `number` as before. An `i32` counter stops
on overflow; this one does not, and counts like a `number`. The one difference
would come after 2^53, which takes trillions of rounds to reach.

Measured on an Apple silicon Mac, one pass over 100,000 numbers:

| Loop | `: i32` | `let i = 0` before | `let i = 0` now | plain JS |
|---|---|---|---|---|
| `total += a[i]` | 75 µs | 89 µs | 75 µs | 37 µs |
| `total += a[i] - a[i - 1] + i` | 73 µs | 182 µs | 74 µs | 112 µs |

## Default values

```ts
export function greet(name: string = "world"): string {
  return `hello ${name}`;
}

greet();
```

```rust
pub fn __export_greet(name: Option<js_sys::JsString>) -> js_sys::JsString {
    // ... `None` when JavaScript leaves the argument out
    greet(match name { Some(value) => __str_from_js(value), None => __default0() })
}

fn __default0() -> Str {
    return Str::ascii("world");
}

greet(__default0());  // a call inside the file that leaves the argument out
```

- Functions, methods and constructors can have them. As in JS, a value is worked
  out at each call that leaves the argument out, after the arguments given.
- It cannot use the other parameters or `this`.
- The type may be left out when the value is a plain number, text or `true`/`false`, as in TS:
  `by = 2` is a `number`, `greeting = "hi"` a `string`. For any other value, write the type.
- The parameters with values must come last.
- A function used as a value takes every argument: its type says nothing of
  default values.
- A [`?` parameter](#t--undefined) is one whose value is `undefined`.
- From JavaScript, an exported parameter with a default value gets it when the
  argument is left out or `undefined`. `null` is not a value of its type, so it
  stops the program. Only a type [with `null` or `undefined`](#exports-that-may-be-empty)
  accepts it.
- Not supported: defaults of arrow functions.

## `new Array(n).fill(value)`

```ts
const counts: number[] = new Array(10).fill(0);
```

Also `Array(n).fill(value)` and `new Array<number>(n).fill(0)`. The value must be a
number, a text or a boolean: JavaScript puts the one value in every place, so an object
or array would be shared, and tsrs would copy it differently. For those, write
`Array.from({ length: n }, () => ...)`. A length that is not a whole number from 0 up
stops the program, as `RangeError` does. `new Array(n)` alone makes holes in JS, so it
is an error.

## Intersections

`A & B` is an object that has the properties of both: `type Person = Named & Aged`,
`(Named & Stamp & { tag: string })[]`. It is one interface of its own, the same for the same types in
any order (`A & B` and `B & A` are the same type), so a value of one is a value of the other. The types
must be interfaces or object types, with no class, and a property that is in both must have the same
type. A class instance cannot be given as an intersection, since it is not one of the interfaces.

## Number literal types

`type Dice = 1 | 2 | 3 | 4 | 5 | 6`, `-1 | 0 | 1` and a lone `1` are written as types, and tsrs treats each as
a `number`. It does not check which number: the file is valid TypeScript, so `tsc` does. Because tsrs
cannot tell that a `switch` over `Dice` has every case, give it a `default`.

## Patterns inside patterns

`const { at: { x, y }, size: { w: width } } = shape`, `const [[a, b], c] = rows` and the same in a parameter
(`function area({ size: { w, h } }: Shape)`) take each name from the part it names. A pattern inside a
pattern cannot have a default value (`{ p: { x } = d }`): give the names defaults instead.

## Computed keys

`{ [key]: value }` works where a `Record` is wanted: `const counts: Record<string, number> = { [word]: 1 }`.
The key is a text (or a number, for `Record<number, V>`) worked out when the literal runs, and a key that
comes twice keeps the last value, as in JS. It cannot be used in an object of an interface or class, or in a
`Record` whose keys are a list of texts (`"a" | "b"`): tsrs cannot check which keys it makes.

## `toSorted` and `toReversed`

`a.toSorted(compare)` and `a.toReversed()` give a changed copy and leave `a` alone: they are written as
`a.slice().sort(compare)` and `a.slice().reverse()`, so `toSorted()` without a comparison sorts as texts,
as `sort()` does. `toSpliced` and `with` are not supported yet.

## `never`

A function or a method that always throws may be written `: never`, as in
`function fail(message: string): never { throw new Error(message); }`. Every path of its body must end
in `throw` (or in a call of another `never` function), and it cannot `return`. A call of it ends the path,
so a function needs no `return` after it, and `if (x === null) fail("x");` narrows `x`; and it fits
wherever any type is wanted: `return fail("no")`, `m.get(k) ?? fail("missing")`, `n > 0 ? n : fail("no")`.
`never` is only supported on functions and on methods of classes that nothing extends or implements
(not on arrows, function types, interfaces or abstract methods yet).

A **parameter** may be `never`, as in `function assertNever(x: never): never`, the usual way to make `tsc`
check that a `switch` or an `if` chain covers every case: `default: return assertNever(s);`. It takes
an argument of any type, since `tsc` has already seen that it is `never` there, and in the generated Rust
it is a `()` that nothing reads. The value cannot be used, but it may stand in a template (`${x}`): its text is
empty, because the call is never reached. Only functions that stay inside the program can take one
(an `export`ed function cannot).

## A tuple spread into a call

`f(...pair)` with `pair: [number, string]` gives the function the items, one for each parameter, as
in JS; it also fills a method, a constructor and the leading or trailing parameters (`f("a", ...rest)`).
The tuple must be a variable, since it is read once for each item. A spread of an array of any
length is still an error: tsrs cannot tell how many arguments it makes.

## `Object.fromEntries` and `new Map(pairs)`

`Object.fromEntries(pairs)` makes a `Record<string, V>` from a list of `[string, V]` pairs, and
`new Map(pairs)` a `Map` from a list of `[key, value]` pairs that is not written out. A key that comes
twice keeps the last value, as in JS. The pairs of a callback need their type written
(`words.map((w): [string, number] => [w, w.length])`): tsrs does not guess a tuple from `[a, b]`.

## Defaults for type parameters

A class, an interface or a `type` may give its type parameters a default: `class Box<T = number>`,
`interface Pair<A = string, B = number>`, `type Maybe<T = string> = T | null`. Written without types
(`const b: Box`) or with fewer (`Pair<boolean>`), the rest are the defaults. A default is a built-in type
(`number`, `string`, `boolean`, `i32`, arrays of them), and none that is required may follow one that
has a default. Functions cannot have defaults: their types come from the arguments.

## `substr`, and `set.values()`

`s.substr(start, length)` is as in JS: a negative start counts from the end, and the second number is
a length, not an end. `set.values()` and `set.keys()` are the items of the set, in the order they were
added; like `map.keys()` they can be looped over, spread and given to `Array.from`, and
`set.values().next().value` is the first one. `set.entries()` is a list of `[item, item]` pairs.

## `map.keys().next().value`

`map.keys().next().value` and `map.values().next().value` give the first key or value, or
`undefined` for an empty map (the usual way to drop the oldest entry of an LRU cache). They are written
as `[...map.keys()].at(0)`, so they copy every key: fine for a small cache, slower than JS for a big one.
`.next()` on its own, and `.done`, are still not supported, and `Set` has no `values()` yet.

## `??=` on a slot, and as a value

`record[key] ??= value` assigns only if the slot is `null` or `undefined`, and
`(groups[key] ??= []).push(item)` is the usual way to group. The target and the key are read twice,
so each must be a name, a literal, `this` or a field or index of those (`item.type`, `w[0]`): a call
such as `k.trim()` is an error, so that nothing runs twice. `(x ??= value)` is the target
afterwards, which is never `null`. A template of such parts (`${w.length}`) can be the key too.

`||=` with a list, an object, a `new` object or a function on the right means the same, because those
are never falsy: `(groups[key] ||= []).push(item)` and `this.items ||= new Map<string, i32>()`.
With a number, text or boolean on the right it stays refused (`0` and `""` are falsy, so it would
not be `??=`).

## Comparing functions

`===` and `!==` between two functions are true only for the very same one, as in JS: a listener is
removed with `handlers.filter((x) => x !== h)`. A function written with `function name() {}` is made
anew each time it is used as a value, so it cannot be an operand itself: keep it in a variable
first (`const f = name;`).

## Getters and setters through an interface or a base class

A class that others extend may have getters and setters, and an interface property may be given by
them: a getter alone for a `readonly` property, a getter and a setter for any other. The types
must agree (`` `b` needs a setter ``, `` `a` is `string`, not `i32` `` are the errors). A subclass
may override a getter.

## Callbacks that take fewer parameters

A callback of `map`, `filter`, `forEach`, `some`, `every`, `find`, `findIndex`, `flatMap` and the like may leave out
the parameters it does not use, all the way to none: `a.map(() => 0)`, `a.forEach(() => { n++; })`,
`Array.from({ length: n }, () => [])`. (`reduce` still needs its total and item.) A callback that is not written as an
arrow function (a variable holding a function with no parameters) must still take the item.

## Inline object types in generic code

An object type written in place may name the type parameters around it:
`private heap: { p: number; v: T }[] = []` inside `class Queue<T>`, or `{ index: number; item: A }[]` as the
result of `function pairs<A>(...)`. It becomes an interface of those parameters (`__Obj1<T>` in the generated Rust),
copied for each type it is used with like any generic interface. A `T extends X` bound on the class is not
carried over to it.

## Generic keys

A generic class or function may key a `Map` or a `Set` by its type parameter
(`class Counter<K> { seen = new Map<K, number>() }`). Each copy checks its own key: `Counter<string>`
and `Counter<number>` are fine, `Counter<number[]>` is an error that names the copy.

## `NaN` and `Infinity`

`NaN`, `Infinity` and `-Infinity` are numbers, and so are `Number.NaN`,
`Number.POSITIVE_INFINITY` and `Number.NEGATIVE_INFINITY`. As in JS, `n === NaN` is always false:
use `Number.isNaN(n)`. A program that declares its own `NaN` or `Infinity` uses that.

## A map as pairs

`map.entries()`, `[...map]`, `Array.from(map)` and `for (const pair of map)` give the entries as
`[key, value]` pairs in the order they were added (a tuple, see [tuples](#tuples)). They are a
copy: changing the array does not change the map.

## The array in a callback

`map`, `filter`, `forEach`, `reduce`, `some`, `every`, `find...` and `flatMap` may ask for the
array itself after the index: `xs.filter((x, i, arr) => arr.indexOf(x) === i)` keeps the first
of each value. It must be an arrow function (a named function with that parameter is an error).
The array is the same one, not a copy.

## `reduce` without a first value

`items.reduce((a, b) => a + b)` starts with the first item as the total and goes on from the
second, as in JS (`reduceRight` starts with the last). The result is an item, so it has the item
type. An empty array stops the program, where JS throws a `TypeError`. The index a callback may
ask for starts at 1, as in JS.

## `n.toLocaleString(locale)`

A number written for a language: `(1234567.891).toLocaleString("en-US")` is `"1,234,567.891"`
and `"de-DE"` gives `"1.234.567,891"`. The host (the browser or Node) does it, so the answer is
JavaScript's own, and with no locale it is the user's. The options object
(`{ style: "currency" }`) is not supported. It works on `number` and `i32`.

## `fill` and `Array.isArray`

`a.fill(value, start, end)` works on any array, with JS's rules (a negative position counts
from the end, `end` is optional) and changes the array and returns it. As in JS, every slot
holds the same value, so for objects they are one object. `Array.isArray(x)` is decided by the
type of `x`: `true` for an array or tuple, `false` for anything else; a type that may be either
(`number[] | null`) is an error. It does not narrow.

## Object literals with no type written

`const o = { a: 1, b: { c: "x" } }`, `[{ id: 1 }, { id: 2 }]`, `console.log({ n })` and
`JSON.stringify({ ok: true })` work without a type: the object has the shape of its fields, and objects with the
same field names and types are one type (`p = { x: 3, y: 4 }` fits the `p` above). Messages show it as
`{ a: number; b: { c: string } }`. It is its own type, not a structural one: a literal does not fit a
parameter of an interface that has the same fields (as before, write the type: `const n: Named = { ... }`),
and `null` or `[]` as a value need a type written. A number in a literal is a `number`, never an `i32`.

## `encodeURIComponent` and the other URI functions

`encodeURIComponent`, `decodeURIComponent`, `encodeURI` and `decodeURI` take a text and give a text, answered by the
browser's own functions. A text they reject (a lone `%`, a lone surrogate) throws a `URIError` with the message
`URI malformed`, which `try`/`catch` and `instanceof URIError` handle as in JavaScript (in a program with no
`try` at all, it stops the program, as every uncaught error does).

`SyntaxError`, `EvalError` and `URIError` can be made with `new`, thrown, caught, asked with `instanceof` and
extended, like `RangeError` and `TypeError`. They are all one `Error` type in Rust; `e.name` says which.

## `a.length = n`

`a.length = 0` empties an array and `a.length = n` cuts it to `n` items, for every handle to it. Making an array
longer would leave holes, which tsrs cannot hold, so that stops the program where JavaScript carries on.

## `this` as a return type

`add(part: string): this { ...; return this; }` lets calls chain: `new Builder().add("a").add("b").build()`. It works in
generic classes, and a class that extends the one with the method gets itself back (`new Derived().bump().double()`).
`this` is only allowed as the return type of a method, not for a parameter or a property.

## `switch` over every member of an enum

A `switch` on a number enum whose cases name every member is exhaustive, as in TypeScript: the function needs no `default` and
no `return` after it. (A text enum and a union already were.) Leave one member out and the function is refused as before.

## `Object.keys` and `Object.values` of an enum

`Object.keys(Dir)` is the member names as `string[]`, and `Object.values(Dir)` the members as `Dir[]`, for a text enum, in the
order written. A number enum is refused: in JS it also lists the numbers back to the names (`Object.keys(Color)` is
`["0", "1", "Red", "Green"]`), which no type can say; write the members out.

## Arrow functions passed to generic functions

`uniq(words, (s) => s.toLowerCase())`, `mapAll(nums, (n) => n > 2)`, `fold(nums, 0, (acc, x) => acc + x)`: the arrow need not
write its result type. The types of the other arguments fix the type of its parameters, and the result is worked out
from its body. Where a parameter's type is only fixed by the arrow itself, the result type must still be written.

## Generic arrow functions

`const first = <T>(items: T[]): T => items[0];` at the top level is a generic function, as if written `function first<T>(...)`: copied for each
set of types it is used with, with `T extends X` allowed. It needs its return type written, cannot be exported to
JavaScript or have default or rest parameters, and a generic arrow written inside a function is still rejected.

## A value that may be empty, as text

`${x}`, `"a" + x` and `String(x)` work for a `string`, `number` or `boolean` that may be `null` or `undefined`, and
give `"null"` or `"undefined"` for the empty value, as JavaScript does (`${o.a}` where `a?: number` is `"undefined"`
when it is left out).

## `switch` on a property or any value

`switch (this.state)`, `switch (job.status)`, `switch (list.length)`, `switch (parity(n))`: the subject need not be a variable. A
value that is not a variable is first put in one (`{ const __switch = this.state; switch (__switch) { ... } }`), so it is read
once, as in JS. `switch (t.kind)` is a union told apart by `kind` when `t` holds a union, and an ordinary property when `t`
holds one object type, so a field called `kind` or `type` may hold `"a" | "b"` in an interface that is no part of a union.
(An interface that is in a union still needs one literal `kind` in each member.)

## `switch (true)`

`switch (true) { case n > 90: return "A"; case n > 80: return "B"; default: return "C"; }` runs the first `case`
whose condition holds, as in JavaScript. It becomes an `if` / `else if` chain, so each `case` must end by leaving the
`switch` (`break`, `return`, `continue`, `throw`; the last one may just stop), and two cases cannot share a body (join
their conditions with `||`). A `break` anywhere but at the end of a `case` is an error.

## `replace` with a function

`s.replace(/a/g, (m) => m.toUpperCase())` and `replaceAll` call the function with each match, as text, and use
what it returns. JavaScript also passes the groups and the position; here only the match is given, and the function
must be written with its one parameter (`(m) => ...`, or `(_m) => ...` if unused).

## An array as text

`a.toString()`, `String(a)`, `` `${a}` `` and `"x" + a` give the items joined with commas, as in JavaScript
(`[1, 2.5]` is `"1,2.5"`, and a `null` item is empty). The items must be what `join` accepts: numbers, booleans,
texts (and those or `null`). An array of arrays or of objects is rejected.

## Names that only Rust uses

`Result`, `Option`, `Box`, `Cell`, `Field`, `Str`, `Vec`, `Rc` and a few more are names of the generated Rust, not of
TypeScript, so a file may declare a type of that name (`type Result = Ok | Err`, `class Box`). It is called
something else in the generated Rust, as when two files declare the same name, and messages show the name
you wrote. The names of TypeScript's own types (`Array`, `Map`, `Set`, `Record`, `Error`, `HTMLElement`, ...) and
of Rust's primitive types (`u8`, `bool`) are still reserved.

## Type predicates

A function may say `x is T` as its result: `function present(x: number | null): x is number`, or an arrow
function `(x): x is number => x !== null`. It returns a `boolean`, and `a.filter(present)` or
`a.filter((x): x is number => ...)` then gives `number[]` when the items are `number | null`. That is
all a predicate does: it does not narrow `x` in an `if (present(x))` (only checks written out do), and
`filter` takes the items out of `T | null` only: for other unions the items keep their type. `asserts x is T`
is not supported.

## An `enum` inside a function

`enum Color { Red, Green }` may be written in a function body. It is a type of the whole file, as if it were
at the top level (it has no variables to capture), so two functions cannot each declare an enum of the same
name: that is an error, "type `Color` is declared twice".

## `Math` and `Number` functions as values

`a.map(Math.floor)`, `a.every(Number.isInteger)` and `a.map(Number.parseFloat)` work: the function is made into
`(value) => Math.floor(value)`, which takes its types from where it is used. It is for functions of one
argument; `Math.max` and the like, which take several, are rejected by the count, as in `a.map((x) => Math.max(x))`.

## `with` and `toSpliced`

`a.with(i, v)` is a copy of `a` with one item replaced, and `a.toSpliced(start, count, ...items)` a copy with
`splice` done on it; the array itself is not changed, so both work on a `readonly` array. A negative `i` counts
from the end. One difference from JS: an `i` outside the array, where JS throws a `RangeError`, **stops** the
program (as `list[i]` does), since it cannot be caught.

## `Array.of` and `void`

`Array.of(a, b)` is the array `[a, b]`. `void x;` and `void f();` as a statement evaluate their operand and
drop it (`void` as a value, which is always `undefined`, is not supported).

## `Array.from(items, fn)`

`Array.from(items, fn)` is `[...items].map(fn)`: the items of an array, a string, a `Set`, or a `Map` (as
`[key, value]` pairs), or of `map.keys()`, `map.values()` and the like, each made into something by `fn`,
which gets the item and its place, as in JS. `Array.from(map, ([k, v]) => ...)` is the usual form.

## `Array.from({ length: n }, ...)`

```ts
const squares: number[] = Array.from({ length: 5 }, (_, i) => i * i);
```

is `range(5).map(...)`: the numbers 0 to `n - 1`, each made into an item. The first
parameter must be named with a leading `_`, since JS passes `undefined` there. A
length that is not a whole number from 0 up stops the program (JS throws a
`RangeError`). `Array.from({ length: n })` without a callback is not supported.

## `String.fromCharCode`

`String.fromCharCode(a, b, ...)` makes a string of UTF-16 code units, each number
taken modulo 65536 as in JS (`NaN` and infinities give 0). It is the other half
of `s.charCodeAt(i)`. `String.fromCodePoint` and `String.raw` are not supported.

## Rest parameters

```ts
function sum(first: number, ...rest: number[]): number { /* ... */ }

sum(1, 2, 3);
sum(1, ...list, 10);
```

```rust
fn sum(first: f64, rest: Array<f64>) -> f64 { /* ... */ }

sum(1.0, Array::from_vec(vec![2.0, 3.0]));
sum(1.0, { /* `list` and then `10`, copied into one new array */ });
```

The rest parameter is an ordinary array, made again for each call, so the
function may change it without touching what the caller spread into it. It works
on functions, methods, static methods and constructors; `...` in a call may also
fill it from an array, a set or a string, as in an array literal.

- A call that gives fewer arguments than there are parameters before it is an
  error, as is a `...` that would fill one of those. Parameters before the rest
  may have a default value or be optional (`function sum(base = 10, ...more:
  number[])`): `sum()` uses the default and an empty array, and `sum(1, 2, 3)`
  gives `base` the `1`. A default is used only when the argument is left out.
- Not yet: on an exported function, on an arrow function or in a function type, and a function with a rest parameter
  used as a value (`const g = sum`).
- Spread arguments are supported for these, for `push` and `unshift`, and for
  `Math.max` and `Math.min` (`Math.max(...list)`, a list of `number` or `i32`;
  no items give `-Infinity` for a `number` list and stop for an `i32` list),
  not for other calls.

## `switch` on a number

```ts
export function status(code: i32): string {
  switch (code) {
    case 200:
    case 201:
      return "ok";
    case -1:
      return "none";
    default:
      return "other";
  }
}
```

```rust
fn status(code: i32) -> Str {
    match code {
        200 | 201 => {
            return Str::ascii("ok");
        }
        -1 => {
            return Str::ascii("none");
        }
        _ => {
            return Str::ascii("other");
        }
    }
}
```

`match` picks an arm as `switch` picks a `case`; `|` lists several values for one
arm, and `_` is every other value. It works on a `number` too, where it compares
as `===` does: `-0` is `0`, and `NaN` matches no case.

- Each `case` is a number written out, perhaps after `-`: not a constant or a
  calculation.
- An `i32` can only have cases that are whole numbers it can hold.
- As with other `switch`es, a `case` with statements must end with `break`,
  `return` or `continue`, and `default` must come last.
- Only a `default` makes some case always match, so a function that ends with
  such a `switch` needs one.
- The subject must be a variable: copy a property into a `const` first.

## `throw`

```ts
function positive(n: i32): i32 {
  if (n > 0) {
    return n;
  }
  throw new Error(`not positive: ${n}`);
}
```

```rust
fn positive(n: i32) -> i32 {
    if n > 0 {
        return n;
    }
    __throw("Error", &Str::concat(&[&Str::literal(0, "not positive: "), &Str::from(n)]));
}

fn __throw(error: &str, message: &Str) -> ! { /* panics: see below */ }
```

- `!` is the type of a function that never returns, like `never` in TypeScript.
  So the compiler knows that no `return` is missing, and narrowing after
  `if (x === null) { throw ... }` works as in TypeScript.
- An error is made with `new Error(message)`, `new RangeError(message)` or
  `new TypeError(message)` (the message may be left out), and thrown with
  `throw`, also from a variable: `const problem: Error = ...; throw problem;`.
- In a program with a [`try`](#try-and-catch), an error that nothing catches
  **reaches the JavaScript that called the export, as an exception of the same class
  (`Error`, `RangeError` or `TypeError`) with the same message**, and the program
  goes on as in JS: top-level variables keep their values. Only a `throw` in an
  arrow function or at the top of the file, and any `throw` in a program
  with no `try` at all, [stops the program](#when-a-program-stops) instead, with its
  message and the line of the `throw`. **That differs from JavaScript**: the caller
  of the export gets a `WebAssembly.RuntimeError` rather than your `Error` (the
  message is reported on the console), and the program starts again from the
  beginning, so top-level variables lose their values.

## `try` and `catch`

```ts
function check(n: i32): i32 {
  if (n < 0) {
    throw new RangeError(`negative: ${n}`);
  }
  return n * 2;
}

function safe(n: i32): string {
  try {
    return "ok " + check(n);
  } catch (e) {
    return e instanceof RangeError ? "range " + e.message : "other";
  }
}
```

```rust
// `check` can throw, so it returns `Result`: the value, or the error.
fn check(n: i32) -> Result<i32, Error> {
    if n < 0 {
        return Err(Error::new("RangeError", /* "negative: " + n */));
    }
    return Ok(n * 2);
}

fn safe(n: i32) -> Str {
    // The `try` body is a block that can be left early with the error.
    let __caught: Option<Error> = '__try: {
        return Str::concat(&[&Str::ascii("ok "), &Str::from(
            match check(n) { Ok(value) => value, Err(error) => break '__try Some(error) },
        )]);
        None
    };
    match __caught {
        Some(e) => { /* the catch */ }
        None => unreachable!(),
    }
}
```

New Rust concepts: **`Result<T, E>`** is `Ok(value)` or `Err(error)`, which is how
Rust reports a failure without exceptions; **`?`** after a call means "if it is an
`Err`, return it from this function too", which is how an error flies up through
calls here; a **labelled block** (`'name: { ... break 'name value; ... }`) is a
block that can be left early with a value.

- Only a function that can throw returns a `Result`: one that throws outside of any
  `try` body, or calls one that does. The others, and every program without a
  `try`, are written as before, so they cost nothing.
- `catch (e)` or `catch`; `e` is an `Error` with `name` and `message`, both
  strings. `e instanceof Error`, `RangeError` and `TypeError` work on it. A
  destructured `e`, and `instanceof` with anything that is not `Error` or a class of the program, are errors that say so.
- **`finally`** runs on every way out of the `try`: the end of the body or of the
  `catch`, a `return` in either (its value is worked out first, as in JS), and an
  error that nothing catches (which goes on after it). A `return` in the `finally`
  wins over what was being returned or thrown. `break` and `continue` cannot
  leave a `try` that has a `finally`, as for any `try`. In Rust the `finally` is
  written once after the `try`, and again before each `return` inside it.
- **Where it differs from TypeScript:**
  - `e` is typed `Error`, where TS has `unknown` (with `strict`), so `e.message`
    works without a check. A file that tsrs accepts is still valid TS.
  - Plain functions, **methods** and **constructors** pass an error on to their
    caller (one that can throw returns `Result<T, Error>`, a constructor's `T` being
    the new object, and `?` follows its calls). In an **arrow function, a getter or
    at the top of the file** an error
    that is not caught there **stops the program**, as `throw` did before `try`
    existed: it cannot be caught by a `try` around the call.
  - `break` and `continue` cannot leave a `try` body (an error says so): set a
    flag and act on it after the statement. They work in the `catch`, and in loops
    inside the body.
  - A runtime stop (an index out of range, `!` on `null`, an unfinished call) is
    **not** an error that `catch` gets: it stops the program, as before.
  - `Error` has no `stack` or `cause`, cannot be printed with `console.log`
    (print `e.message`), and cannot be compared or put in a union yet.

### Classes that extend `Error`

```ts
class NotFound extends Error {
  code: i32;
  constructor(message: string, code: i32) {
    super(message);
    this.code = code;
  }
}

try {
  throw new NotFound("missing", 404);
} catch (e) {
  if (e instanceof NotFound) return e.message + e.code; // `e` is a `NotFound` here
}
```

```rust
// The class is an ordinary class with `message` and `name` fields added; `throw`
// wraps the object in an `Error` that keeps it, and `instanceof` asks it back.
break '__try_1 Some(NotFound::new(Str::ascii("missing"), 404).__to_error());
// ...
e.downcast::<NotFound>().is_some()
```

- A class can `extends Error`, `RangeError` or `TypeError`. It has the fields
  `message` and `name` (the name of the base, as in JS) without declaring them, and
  `super(message)` sets `message`. With no constructor of its own it takes the
  message as JS does: `new Plain()` and `new Plain("text")` both work. It may
  declare `name = "NotFound"`, other fields and methods.
- Where an `Error` is wanted (`throw`, `const e: Error = new NotFound(...)`, an
  `Error[]`), the object counts as one. It is an `Error` that holds the object, with
  the `name` and `message` it has at that moment; `e instanceof NotFound` gives the
  object back, and `e instanceof Error` is true.
- **Rust concept:** `Rc<dyn Any>` is a shared pointer to a value of any type that
  can be asked "are you a `NotFound`?" (`downcast`). Compare `x instanceof NotFound`
  in JS, where the object carries its class; a Rust value does not, so the `Error`
  carries the object as `dyn Any`.
- Not yet: a class that extends a class that extends `Error` (an error that says
  so), `super(message, { cause })`, `stack`. An error that nothing catches and that
  reaches JavaScript is the nearest built-in class, with its `name` and `message`:
  JS has no `NotFound` class to give it.

## Conditions

```ts
if (!user) return;
if (user.name && count) { ... }
```

```rust
if !(user).is_some() {
    return;
}
if ((user.as_ref().unwrap().name.get()).length() != 0) && ((count) != 0) { ... }
```

As in JavaScript, any value can be a condition, in `if`, loops, `? :`, `!`,
`Boolean(x)`, `console.assert`, and on both sides of `&&` and `||` there:

| Type | False when | In Rust |
|---|---|---|
| `number` | `0`, `-0` or `NaN` | `f64::abs(x) > 0.0`, which none of the three passes |
| `i32` | `0` | `x != 0` |
| `string` | `""` | `x.length() != 0` |
| an object, array, `Map`, function or element | never | `true` |
| `T \| null`, `T \| undefined` | there is no value, or the value is false | `x.is_some_and(..)`: is there a value, and does it pass |

A check narrows as `!== null` does: after `if (!user) return;`, `user` is there.
A false condition proves `null` only for what is always true when present: after
`if (count)` fails, `count` may still be `0`.

`a || b` also gives a value, as in JavaScript: `a` if it counts as true, else
`b`.

```ts
const name: string = user.name || "anonymous";
```

```rust
let name: Str = { let __left = user.name.get(); if ((__left).length() != 0) { __left.clone() } else { Str::ascii("anonymous") } };
```

The two sides need one type, as those of `? :` do. What is kept of the left side
is never `null`, so `v || 0` is an `i32` where `v` is `i32 | null`. Unlike `??`,
it also replaces `0` and `""`.

Not yet: `a && b` giving one of its sides outside a condition (use `? :`), a
union of kinds as a condition, and a `filter` or `find` callback returning
anything but a `boolean`.

`_` can be used as a name, for a parameter that is not needed:
`items.map((_, at) => at)`.

## `!` and `as`

```ts
const box = document.getElementById("box")!;
const input = document.getElementById("name") as HTMLInputElement;
const count: i32 = counts.get("a")!;
```

```rust
let r#box: HTMLElement = __web::get_element_by_id(&Str::ascii("box")).expect("a value is missing where `!` or `as` says there is one");
let input: HTMLInputElement = __web::as_input(__web::get_element_by_id(&Str::ascii("name")).expect("..."));
let count: i32 = counts.get(&Str::ascii("a")).expect("...");
```

TypeScript only believes these. tsrs **looks**, and `expect` stops the program,
naming the line, where the claim is wrong: a missing value, or an element that is
no `<input>`. JavaScript would carry on until something used it, if anything did.

| Written | What it may say |
|---|---|
| `value!` | a `T \| null` or `T \| undefined` is there |
| `value as T` | the same; or anything a variable of type `T` could be given, such as an `i32` as a `number`; or one member of a union the value has (`shape as Circle`, `value as number`): the program **stops** if it is another member |
| `element as HTMLInputElement` | the element is an `<input>`; also `as HTMLInputElement \| null` |
| `"on" as const` | the text stays `"on"` |
| `value satisfies T` | the value is checked against `T`: an object or list written out takes the type `T`; any other value keeps its own type (a `number` that satisfies `number \| string` is still a `number`) |
| `[2, 3, 5] as const` | a `readonly` list (and the lists inside it): reading, `for ... of`, `map`, `join` and so on work; `push` and `a[0] = 1` are errors, as in TS |
| `Object.freeze({ ... })`, `Object.freeze([ ... ])` | the same for the fields or items it has itself: as in JS, an object or list inside stays changeable; only a value written out can be frozen |
| `{ mode: "fast", n: 3 } as const` | an object whose fields are `readonly`, as are the lists and objects inside it; a text keeps its literal type, so `DEFAULTS.mode` can be passed where `"fast" \| "slow"` is wanted |

Other assertions, such as `as` from a `string` to a `number`, are errors. Not yet: `<T>value`,
`as const` on a value that is not written out (a variable, a call), and `!` after a `?.` chain. `as const` on a list does not
keep the literal types of its items (`readonly string[]`, where TS has `readonly ["a", "b"]`),
so `typeof DAYS[number]` is not available either.

## Type errors

All type errors are reported in one run:

```
app.ts:2:7: error: cannot compare `number` with `string`
  2 |   if (n === "") {
    |       ^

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

- A union of kinds, such as `number | string`, cannot be a
  [condition](#conditions) until `typeof` has narrowed it.
- `===` needs two numbers or two booleans.
- A function that returns a value must do so on every path.

Syntax errors, unsupported syntax and unknown names stop at the first one. A
`rustc` error in generated code is a bug in tsrs. Its message then names the line
of your file that the code came from:

```
  --> src/w.rs:14:8
   = tsrs: from w.ts:1
```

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
  This can show: with `const k: i32 = -4 % 4;`, `k ** -1` is `-Infinity` in JS
  and `Infinity` in tsrs.
- A stop reports its reason and source line. See
  [When a program stops](#when-a-program-stops).

For editors, [types/tsrs.d.ts](types/tsrs.d.ts) declares `i32` and `toI32`, and
types `pop()` as always returning a value (`tsconfig.json` includes it). TypeScript treats `i32` as `number`, so only tsrs
reports mistakes that mix them. To run a source file in plain Node, use
`node --import ./types/tsrs-runtime.mjs file.ts`. Node does not check overflow.

The generated Rust is in
[tests/snapshots/integers.rs](tests/snapshots/integers.rs). Exported functions
with `i32` parameters check the arguments in their wrapper.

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
    let mut out: Str = Str::ascii("<");
    {
        let mut i: i32 = 0;
        while i < n {
            // `out = out + ...` appends in place instead of copying `out`.
            out.append(Str::concat(&[&s, &Str::from(i)]));
            i += 1;
        }
    }
    return Str::concat(&[&out, &Str::ascii(">")]);
}
```

`Str` comes from the runtime library,
[crates/rt-core/src](crates/rt-core/src), which is copied into every build that
uses strings.

- Numbers and booleans become text only next to a string: `+`, `+=` or `${}`.
  Numbers are written exactly as JS writes them (`1e+21`, `NaN`).
- `s[i]` stops the program if `i` is not a valid position. JS would give
  `undefined`.
- A string of up to 7 UTF-16 units is kept in the `Str` itself, with no memory
  allocation. A short literal is `Str::ascii("abc")` in the generated code, built
  while compiling. A longer one is allocated when first used and shared from then
  on: `Str::literal(3, "a long text")`, where 3 is its number in the file.
  Appending to a copy leaves the original as it was.
- A `const fn`, such as `Str::ascii`, is a Rust function the compiler can run
  while it compiles.
- `for (const c of s)`, `[...s]` and `Array.from(s)` go through the characters:
  `s.characters()` in the generated code, which makes an array of them first. As
  in JS, a surrogate pair such as an emoji is one character here, though
  `s.length` counts it as two.
- `localeCompare` orders text by the rules of the user's language, which only the
  browser knows, so both strings are copied to JavaScript on every call.
  **Sorting 100,000 words with it takes 7 times as long as in JavaScript** (219 ms
  against 32 ms). Comparing with `<` and `>` takes 23 ms against 28 ms, but puts
  `Z` before `a`.
- `<`, `<=`, `>` and `>=` compare strings by their UTF-16 units, as JS does.
- Strings are **copied** when they cross between JS and Wasm. Unpaired surrogates
  survive the trip.

### String methods

| TS | Rust (`Str`) | Notes |
|---|---|---|
| `indexOf`, `lastIndexOf`, `includes`, `startsWith`, `endsWith` | `index_of`, `last_index_of`, `includes`, `starts_with`, `ends_with` | with the optional position |
| `charAt(i)`, `substring(a, b)` | `char_at(i)`, `substring(a, b)` | |
| `at(i)` | `at(i)` | gives a `string \| undefined`; a negative `i` counts from the end |
| `slice` | `slice` | |
| `split(separator)`, `split(separator, limit)` | `split(&separator)`, `split_limit(&separator, limit)` | the limit wraps around as a `uint32`, as in JS |
| `trim`, `trimStart`, `trimEnd` | `trim`, `trim_start`, `trim_end` | JS's list of spaces, which differs from Rust's |
| `toUpperCase`, `toLowerCase`, `toLocaleUpperCase()`, `toLocaleLowerCase()` | `to_upper_case`, `to_lower_case` | see below; the locale forms take no locale, and mean the same |
| `replace`, `replaceAll` | `replace`, `replace_all` | text to find, not a regular expression; `$&` and the like work |
| `repeat`, `padStart`, `padEnd` | `repeat`, `pad_start`, `pad_end` | a result over 2^29 units stops, as JS refuses it |
| `charCodeAt(i)` | `char_code_at(i)` | `NaN` outside the string |
| `codePointAt(i)` | `code_point_at(i)` | `number \| undefined`: `undefined` outside the string; a pair of code units is read as one character |
| `a.localeCompare(b)` | `__locale_compare(&a, &b)` | asks JavaScript; no locale or options |

All give the results JS gives. Rust 1.100.0 follows Unicode 18, newer than the
Unicode 17 of Node: 41 characters have a case pair in Rust only. Node and Chrome 158
leave them as they are, so `toUpperCase` and `toLowerCase` do too (a list in
`rt-core/src/string_case_exceptions.rs`). Every code point and 100,000 random texts
were compared with Node and match. Check the list again when Node, Chrome or Rust
is upgraded, with `tools/fuzz/check_unicode.mjs`.

## `console`

Any value can be printed, and it looks as it does when JavaScript prints it:
numbers, strings, `null`, arrays, objects with their properties, class instances
with their class name, and page elements.

```ts
console.log("shapes", shapes);
console.table(shapes, ["kind"]);
console.assert(shapes.length > 0, "no shapes");
```

```rust
__console::call(__console::Method::Log, &[&Str::ascii("shapes"), &shapes]);
__console::table(&shapes, &Array::from_vec(vec![Str::ascii("kind")]));
__console::assert(shapes.length() > 0, &[&Str::literal(3, "no shapes")]);
```

| Methods | Arguments |
|---|---|
| `log`, `error`, `warn`, `info`, `debug`, `trace`, `dirxml`, `group`, `groupCollapsed` | any values |
| `dir` | one value |
| `table` | a value, then optionally the columns as `string[]` |
| `assert` | a `boolean`, then any values |
| `time`, `timeEnd`, `count`, `countReset` | optionally a name (`string`) |
| `timeLog` | optionally a name, then any values |
| `groupEnd`, `clear` | none |

| Rust | Meaning | TS comparison |
|---|---|---|
| `&dyn Log` | a reference to a value of any type that implements `Log` | a parameter typed with an interface |
| `impl __console::Log for Shape` | how a `Shape` is printed, generated for each type | a class `implements` an interface |

The values are copied into real JavaScript values and given to the real `console`
method, so the browser shows tables, groups and timers as it always does, and lets
you open objects. Differences from JavaScript:

- The copy shows the values at the time of the call. A browser console that you
  open later shows a JavaScript object as it is then.
- Properties, and so the columns of a table, appear in the order the type declares
  them, with `kind` first, not in the order an object literal wrote them. This
  includes an [optional property](#t--undefined) set later.
- A function shows as an anonymous function, without its name.
- An `i32` has no `-0`: where JavaScript prints `-0` for `-i`, tsrs prints `0`.
- A keyboard event shows only its `key`.
- `console.trace` shows the stack of the compiled program: Wasm functions, not
  the lines of your source file.
- A condition that is true makes `assert` do nothing: the real `console.assert` is
  not called. The arguments are still worked out.
- `assert` needs a `boolean`, not any value, and `dir` takes no options.
- Not offered: the non-standard `profile` and `timeStamp`.

Copying does not recurse, so long lists and cycles are safe. The cost grows with
the size of what is printed: avoid it in loops you measure.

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

Reading something **inside** an item, as in `grid[y][x]`, `items[i].score` or
`rows[i].length`, borrows the item where it stands:

```rust
sum += a.with_item(i, |__item1| __item1.get(k)) * b.with_item(k, |__item2| __item2.get(j));
```

`get(i)` would take a handle of its own to the item (counting it up and down
again), which made a matrix product 1.7 times slower. `with_item` runs the closure
`|__item1| ...` on the item while it is borrowed, like passing a callback in TS.
It is used only where nothing that runs in between can change the array: a call
or a change to the page between the brackets reads the item the other way.

- Arrays are **shared**, as in JS. `Array<T>` wraps `Rc<RefCell<Vec<T>>>`, and
  `a.clone()` copies only a handle to the same items.
- Element types must match exactly: an `i32[]` is not a `number[]`.
- `.length` is an `i32`.
- A bad index, read or written, **stops** the program. JS would return
  `undefined` or grow the array. So does using the value of `pop()` or `shift()`
  on an empty array.
- `for ... of` visits items added during the loop, as in JS.
- Exported functions cannot take or return arrays.
- Not yet: comparing arrays.

### Array methods

| TS | Rust (`Array`) | Notes |
|---|---|---|
| `push`, `pop`, `shift`, `unshift` | the same names; `append` and `prepend` for several items | `a.push(x, ...b)` builds a temporary array of what is added; using the value of `pop` or `shift` on an empty array stops |
| `splice(start, count, ...items)` | `splice(start, count, vec![...])`, `splice_from(start)` | changes the array and returns what was taken out |
| `map`, `filter`, `forEach`, `reduce`, `some`, `every`, `findIndex`, `findLastIndex` | `map`, `filter`, `for_each`, ... | see [Closures](#closures) |
| `reduceRight`, `flatMap` | `reduce_right`, `flat_map` | `flatMap`'s function must return an array |
| `Array.from(items)` | the same as `[...items]` | an array, a set, a string, or a map's `keys()` or `values()`; no mapping function |
| `for (const [i, item] of a.entries())` | `for (i, item) in a.entries()` | |
| `a.keys()`, `a.values()`, `a.entries()` as values | `keys_list()`, `copy()`, `entries_list()` | lists, not iterators: `[...a.keys()]`, `Array.from(a.entries())`; `keys` is `i32[]`, `entries` is `[i32, T][]` |
| `find(f)`, `findLast(f)` | `find`, `find_last` | gives an item or `undefined` |
| `at(i)` | `at` | gives an item or `undefined`; a negative `i` counts from the end |
| `flat()` | `flat` | one level: an array of arrays into one array |
| `flat(depth)` | `flat` as many times | the depth is a whole number written out (`flat(2)`) or `Infinity`, since the type of the result follows from it; `flat(0)` is a copy, and a depth larger than the nesting stops at the items. With `Infinity` `tsc` types the result loosely, so write `as number[]` |
| `sort(compare)` | `sort` | |
| `sort()` | `sort_by_text` | numbers and strings: compared as text, as JS does (`10` before `9`) |
| `indexOf`, `lastIndexOf`, `includes` | `index_of`, `last_index_of`, `includes` | numbers, booleans, strings, objects and elements, each also `\| null` |
| `join` | `join` | numbers, booleans and strings, each also `\| null` |
| `slice`, `concat` | `copy`, `slice`, `concat` | a new array; `concat` takes arrays of the same type, not single items |
| `reverse` | `reverse` | changes the array, as in JS |

```ts
function topScores(scores: number[]): string {
  const best: number[] = scores.slice().sort((a: number, b: number): number => b - a);
  const high: number | null = best.find((n: number): boolean => n > 90) ?? null;
  return `${best.slice(0, 3).join(", ")} ${high === null ? "none" : "some"}`;
}
```

```rust
let best: Array<f64> = scores.copy().sort(|a: f64, b: f64| -> f64 {
    return b - a;
});
let high: Option<f64> = best.find(|n: f64, _: i32| -> bool {
    return n > 90.0;
});
```

- Without a comparison, JS sorts items as text (`10` before `9`). `sort()` does the same
  for numbers, `i32`s and strings (each item is turned into text once, and the texts are
  compared code unit by code unit); for any other item it needs a comparison.
- A comparison must put the items in one consistent order. One that does not, such
  as `a - b` where there is a `NaN` or two equal infinities, gives some order in
  both, but **not the same order** as JS. Nothing is lost and nothing stops.
- The comparison is called in a different order than in JS, which shows only if it
  counts or prints its calls.
- `sort` is a port of V8's own, so even a comparison that is not consistent (a
  `NaN` in `a - b`) gives the order that Node gives.
- `sort` keeps equal items in their order, as JS does. It sorts a copy and writes
  it back, so the comparison sees the array as it was.
- `find` **stops** if the callback shortens the array, like `findIndex`.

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
- A `#name` member (field, method, `static`, getter or setter) is a `private` one, and `this.#name`
  is read and written as such. The file is changed before anything else is done with it: `#count`
  becomes `private _count`, so a class may have `#count` and `get count()`. The one thing that
  differs is a class with both `#x` and `_x` (an error: declared twice). `#x in object` is not
  supported.
- **Cycles are freed between calls.** Objects that refer to each other (a tree
  whose nodes point to their parent) cannot be freed by their reference counts, so
  each type that can refer to itself is registered with a [cycle
  collector](#cycles), which runs when a call from JavaScript ends. A cycle that
  goes through a function value, or through a field that is never `null`, is still
  never freed: break it with a [`WeakRef`](#weakref).
- Exported functions cannot take or return objects, and classes cannot be
  exported.
- **Parameter properties**: `constructor(private x: i32, public readonly y: string)`
  declares the fields `x` and `y` and starts the constructor with `this.x = x;
  this.y = y;`, as TS does. A default value works (`private w: number = 1`). Node's
  type stripping refuses this syntax, so the tests compare with what `tsc` makes.
- Not yet: `static` members in a class that others extend, and
  classes that are generic and extend (see Inheritance).
- Some type names are taken, such as `Str`, `Rc` and `u8`.

### Methods in interfaces and object literals

```ts
interface Greeter {
  greet(name: string): string;
}

const greeter: Greeter = {
  greet(name) {
    return `hello ${name}`;
  },
};
```

```rust
let greeter: Rc<Greeter> = Rc::new(Greeter { greet: Field::new({
    Rc::new(move |name: Str| -> Str {
        return Str::concat(&[&Str::ascii("hello "), &name]);
    })
}) });
```

A method written this way is **a property that holds a function**, the same as
`greet: (name: string) => string` and `greet: (name) => ...`. `?` after the name
makes it optional: call it with `?.()`. Parameter types may be left out, taken
from the interface, as for [arrow functions](#arrow-functions-without-types).

- `this` cannot be used in a method of an object literal, where JavaScript means
  the object: name the object, or use a class.
- A method in an interface writes its return type.
- A class does not satisfy such an interface, as types match by name.
- Not yet: getters in object literals and interfaces, `extends` between
  interfaces, and overloads.

### Getters and setters

```ts
class Size {
  private stored: number = 0;

  get value(): number {
    return this.stored;
  }
  set value(next: number) {
    this.stored = next < 0 ? 0 : next;
  }
}

size.value += 1;
```

```rust
impl Size {
    fn value(self: &Rc<Self>) -> f64 {
        return self.stored.get();
    }

    fn __set_value(self: &Rc<Self>, next: f64) {
        self.stored.set((if next < 0.0 { 0.0 } else { next }));
    }
}

size.__set_value(size.value() + 1.0);
```

Rust has no properties that run code, so both are methods and each use is a call.
The checker, which knows the type of `size`, decides which.

- A getter writes its return type. A property may have a getter, a setter or both;
  using the missing one is an error, where JavaScript would give `undefined` or
  fail.
- `private` can be written on either, and works for each by itself.
- `+=`, `++` and the like call the getter, then the setter. For that, what is
  before the dot must be a variable or `this`.
- As with a method, `this.value` cannot be used in a constructor before every
  field has a value.
- `static get name()` and `static set name(v)` work like the ones of objects: `Class.name` calls
  them, and `Class.name = x` calls the setter. A name with only a getter cannot be assigned, one
  with only a setter cannot be read, and `+=` and the like on one is an error (write
  `Class.name = Class.name + 1`).
- An interface that is only an index signature, `interface Counts { [word: string]: number }`
  (or a `number` key), is `Record<string, number>` under another name, with the same rules
  (a read gives `V | undefined`). With other members it is an error.
- An arrow function whose body is an assignment or `++`/`--` gives its value, as in JS:
  `() => ++count` returns the new count. Where nothing is wanted (a `void` callback such as
  `forEach(x => total += x)`), it only does the assignment.
- An interface that is only a call signature, `interface Op { (a: number, b: number): number }`,
  is the function type `(a: number, b: number) => number` under another name, and is used
  the same way. An interface that has a call signature and anything else (properties, or
  more than one signature), a generic or `new` signature is an error.
- `structuredClone(value)` gives an independent deep copy of anything `JSON.stringify` can write and
  `JSON.parse` can make (numbers, texts, booleans, `null`, arrays, tuples, `Record`s, interfaces,
  unions of objects with a `kind`, enums). It is done through text, so it differs from JS in
  three ways: two references to one object inside the value become two separate copies (JS keeps
  them one), `NaN` and `Infinity` stop the program (JS keeps them), and a class, `Map`, `Set`,
  `Date` or `undefined` is an error that says what JSON lacks.
- `static { ... }` blocks run once, in the order written among the `static` fields, and may
  use the fields above them (`Table.squares.push(...)`) and declare local variables. `this`
  and `return` cannot be used in one, as in TS.

### `static` members

```ts
class Ids {
  static next: i32 = 1;
  private static readonly prefix: string = "id";

  static take(): string {
    const taken = `${Ids.prefix}-${Ids.next}`;
    Ids.next++;
    return taken;
  }
}
```

```rust
thread_local! {
    static __g___Ids__next: Global<i32> = const { Global::new() };
    static __g___Ids__prefix: Global<Str> = const { Global::new() };
}

fn __Ids__take() -> Str {
    // `readonly`, so copied into a local first, as a top-level `const` is.
    let __Ids__prefix: Str = __g___Ids__prefix.read();
    let taken: Str = Str::concat(&[&__Ids__prefix, &Str::ascii("-"), &Str::from(__g___Ids__next.read())]);
    __g___Ids__next.write(__g___Ids__next.read() + 1);
    return taken.clone();
}
```

A `static` field belongs to no object, so it is a [top-level
variable](#top-level-variables), and a `static` method is a function. Their names
in Rust start with `__`; error messages and stops show `Ids.next`.

- Fields get their values where the class is written, in order, among the
  top-level variables. A type may be left out, as for a variable.
- `readonly` and `private` are enforced, and a `static readonly` field can be
  narrowed by a check, like a `const`.
- A static name and a member of each object may be the same, as in TypeScript.
- Write the class name, `Ids.next`: `this` cannot be used in a `static` member.
- Reading a field **before it has its value stops** the program, also one further
  down the same class, where JavaScript gives `undefined`. Writing `Ids.x` above
  the class is an error. A static method reached through another function above
  the class runs, where JavaScript throws, just as `new` does.
- Not yet: `static` blocks, and exporting a class to JavaScript.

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

[Exported functions](#exports-that-may-be-empty) can take and return a number,
boolean or string that may be `null`.

## `T | undefined`

```ts
interface Options {
  name: string;
  size?: i32;
}

const size: i32 | undefined = options.size;
if (size !== undefined) { total += size; }
const both: Options = { ...defaults, ...options };
```

```rust
struct Options {
    name: Field<Str>,
    size: Cell<Option<Option<i32>>>,   // there at all? and if so, `undefined`?
}

let size: Option<i32> = options.size.get().flatten();
if size.is_some() { total += size.unwrap(); }
// in the spread: a property the later object lacks keeps the earlier value
let __1_size = __spread1.size.get().or(__0_size);
```

- `?` after a property, a class field or a parameter makes its type
  `T | undefined`. You can also write that type on variables, class fields,
  parameters and results. On an interface property, write `?`.
- It works like [`T | null`](#t--null): check with `!== undefined`, give a
  fallback with `??`, or reach through with `?.`.
- `null` and `undefined` are **kept apart**, as TypeScript keeps them. Comparing
  a `T | undefined` with `null`, or with a `T | null`, is an error.
- As in JavaScript, a property that is missing differs from one set to
  `undefined`: `console.log` shows only the second, and in `{ ...a, ...b }` only
  the second replaces what came before. This is the second layer of `Option`.
  `flatten` is like reading a property in TS: both give `undefined`.
- `find`, `findLast`, `at`, `map.get` and `?.` give a `T | undefined`:
  `const user: User | undefined = users.get(id);`.
- `console.log` lists properties in the order **declared**, also those added
  later, where JavaScript lists them in the order they came.
- `T | null | undefined` is allowed (variables, parameters, results, class fields):
  three states, told apart as in JS. `x === null` and `x === undefined` each narrow
  to what is left; `??`, `?.`, `||` and `if (x)` treat both as nothing; `x!` stops on
  either. A `T | null` or `T | undefined` goes into it, but it does not go back
  without a check. In Rust it is an `Option` inside an `Option`.
- `x?: T | null` on a property or parameter is a `T | null | undefined`; on a plain
  object, missing still differs from `undefined` in `console.log`.
- `x == null` and `x != null` (also `== undefined`, and with `null` on the left) ask about
  both, as in JS, and narrow like `===`. `==` against anything else is still an error: it
  would convert its sides, which tsrs does not.
- Not yet: a plain interface property written `x: T | null |
  undefined` (write `x?: T | null`), arrays, maps and sets that hold `undefined`.
- `pop()`, `shift()` and `a[i]` still give the item, and stop where there is none.

### `null` or `undefined`

Where the items of an array, the values of a map or the end of a `?.` chain may be
`null`, JavaScript may give `null` (an item) or `undefined` (nothing). Rust has
one `None` for both, so such a value may only be used where that makes no
difference: before `??`, compared with something that is never `null` or
`undefined`, before another `?.`, or as a statement.

```ts
const tags: Map<string, string | null> = new Map<string, string | null>();
const tag: string | null = tags.get(name) ?? null;    // accepted
const wrong: string | null = tags.get(name);          // an error in tsrs
```

## Exports that may be empty

```ts
export function half(n: number | null): number | null {
  return n === null ? null : n / 2;
}
```

```rust
#[wasm_bindgen(js_name = "half", unchecked_return_type = "number | null")]
pub fn __export_half(#[wasm_bindgen(unchecked_param_type = "number | null")] n: JsValue) -> JsValue {
    __stops::enter();
    let __result = match half(if n.is_null() { None } else { Some(__js_number(n)) }) { Some(value) => JsValue::from(value), None => JsValue::NULL };
    __stops::leave();
    __result
}

fn half(n: Option<f64>) -> Option<f64> {
    return if n.is_none() { None } else { Some(n.unwrap() / 2.0) };
}
```

A `JsValue` is any JavaScript value, much like `unknown` in TypeScript.
wasm-bindgen's own `Option` would take `null` and `undefined` alike, and always
give back `undefined`.

- Exported functions take and return `T | null` and `T | undefined`, where `T`
  is `number`, `i32`, `boolean`, `string` or a [text union](#texts-as-types),
  also as `?` parameters and with default values.
- Only the kind of empty named in the type counts. `undefined` for a
  `number | null`, `null` for a `?` parameter, or a value of another type stops
  the program.
- Left out or `undefined`, a parameter with a default value gets it. A
  `T | null` one can still be given `null`.
- The generated `.d.ts` declares these types, so TypeScript checks callers.
- [Arrays](#arrays-that-cross-to-javascript) cross too. Not supported: objects,
  functions and unions.

### `readonly` arrays

```ts
function total(values: readonly number[]): number {
  let sum = 0;
  for (const value of values) sum += value;
  return sum;
}

const prices: number[] = [3, 4];
total(prices); // a `number[]` can be used as a `readonly number[]`
```

```rust
fn total(values: Array<f64>) -> f64 {
```

`readonly T[]`, also written `ReadonlyArray<T>`, exists only for the type
checker: in Rust it is the same `Array<T>`. As in TypeScript:

- `push`, `pop`, `shift`, `unshift`, `sort`, `reverse`, `splice` and assigning
  an item are errors;
- it cannot be passed where a `T[]` is wanted: copy it with `.slice()`;
- `map`, `filter`, `slice`, `concat`, `flat` and `[...values]` give new arrays,
  which can be changed;
- it is a view, not a frozen copy: changes made through another name show.

Stricter than TypeScript: the items must be of exactly the same type. A
`number[][]` can be used as a `readonly number[][]`, but not as a
`readonly (readonly number[])[]`.

## Arrays that cross to JavaScript

```ts
export function negate(values: number[]): void {
  for (let i: i32 = 0; i < values.length; i++) values[i] = -values[i];
}
```

```rust
pub fn __export_negate(#[wasm_bindgen(unchecked_param_type = "number[]")] values: JsValue) {
    __stops::enter();
    let __lent_values = __js::Lent::<f64>::new(values).writing_back();
    negate(__lent_values.array());
    __lent_values.give_back();
    __stops::leave();
}
```

Wasm cannot work on a JavaScript array, so the call works on a **copy**, and
what it changes is written back into the caller's array. To the caller it behaves
as in JavaScript:

```js
const values = [1, 2];
negate(values); // values is now [-1, -2]
```

| Rust | Meaning | TS comparison |
|---|---|---|
| `Lent::<f64>::new(values)` | a runtime type that holds the copy and the caller's array; `::<f64>` says what the items are | `new Lent<number>(values)` |
| `.writing_back()` | keeps a second copy, to find at the end what changed; not added for a `readonly` parameter | no match |
| `give_back(self)` | writes the changes back and uses the `Lent` up, so it cannot be used again | no match |
| `trait Item` | what each kind of item must be able to do | an `interface` that each type implements |

- `number[]`, `i32[]`, `boolean[]` and `string[]` can be taken and returned,
  also as `readonly` ones.
- A function that returns an array it was given returns the caller's own array.
  Any other is a new one. One array passed for two parameters is one array.
- An array that is not changed is not written to, so a frozen one can be read.
- Every item is checked on the way in: a wrong one stops the program.
- The generated `.d.ts` says `number[]`, `readonly number[]` and so on, so
  TypeScript checks callers.
- **Write `readonly` for arrays the function only reads.** Then there is no
  second copy and no comparison at the end: with 100,000 numbers a call that
  added them up took 138 µs instead of 178 µs, one that read one item 60 µs
  instead of 105 µs, and one over 100,000 strings 3.1 ms instead of 3.6 ms
  (Apple silicon; plain JS: 70 µs, almost nothing, and 0.06 ms). If one array is
  passed for a `readonly` parameter and a changeable one, the changes are still
  written back.

A copy cannot stay linked after the call, so these **stop** the program, where
JavaScript would carry on:

- keeping a parameter's array, for example in a top-level variable or in a
  closure that outlives the call: keep `values.slice()`;
- returning an array that the program keeps: return `saved.slice()`;
- passing one array as both a `number[]` and an `i32[]` parameter;
- changing a frozen array.

Also different from JavaScript: after a stop the arrays are unchanged; the
caller's array changes only when the call ends, which code that JavaScript runs
during the call could see; and a `-0` in an `i32[]` becomes `0` if the array is
written back.

Not yet: arrays of arrays, of objects or of values that may be empty,
`T[] | null`, and default values for array parameters.

**Copying costs time**: see [the measurements](#arrays-at-the-boundary).

## Unions

```ts
function describe(value: number | string): string {
  if (typeof value === "number") {
    return `number ${value}`;
  }
  // Here `value` can only be a string.
  return `string of length ${value.length}`;
}
```

```rust
/// `number | string`
#[derive(Clone)]
enum NumberOrString {
    Number(f64),
    String(Str),
}

fn describe(value: NumberOrString) -> Str {
    if matches!(value, NumberOrString::Number(_)) {
        return Str::concat(&[&Str::ascii("number "), &Str::from(value.as_number())]);
    }
    return Str::concat(&[&Str::literal(1, "string of length "), &Str::from(value.as_string().length())]);
}
```

A Rust `enum` value is exactly one of its variants and remembers which, which is
what `typeof` asks. `as_number()` and `as_string()` are generated next to the
`enum` and are used only where the checker has proved which variant is there.

| TS | Rust |
|---|---|
| `number \| string` | `enum NumberOrString`, the same for `string \| number` |
| `number \| string \| null` | `Option<NumberOrString>` |
| a `number` used as a union | `NumberOrString::Number(n)` |
| `typeof x === "string"` | `matches!(x, NumberOrString::String(_))` |
| a checked variable | `x.as_string()` |
| a smaller union used as a bigger one | a `match` that moves it across |

- Combine `number`, `i32`, `string` and `boolean`, with or without `null`.
  `number | i32` is rejected: `typeof` calls both `"number"`. For an `i32` member,
  write `typeof x === "number"`.
- Before a check, a union can be stored, passed on, checked, or put in a template
  literal. `+`, `===`, `.length` and the rest need a check first.
- **Narrowing** works as for [`T | null`](#t--null): in branches, after an `if`
  that returns, on the right of `&&` and `||`, and after an assignment. Only
  variables and parameters are narrowed, and never one that an arrow function
  assigns.
- `??` with a fallback of another type needs a union to put the result in:
  `const label: number | string = count ?? "none";`
- Exported functions cannot take or return unions.
- Not yet: unions mixing objects with simple types, unions with arrays or
  functions. For `"a" | "b"`, see [Texts as types](#texts-as-types).

**Where TypeScript may disagree.** `tsc` and `tsrs` track types a little
differently. `tsc` follows loops and closures more closely, so it can decide that
a branch never runs and report `never` errors there, where `tsrs` sees nothing
wrong. In the other direction, `tsc` assumes a function call leaves a captured
variable's type alone, even when the function assigns it. `tsrs` does not assume
that.

## Object unions and `switch`

The property that tells the members apart is called `kind` below, but may also be called `type`, `tag`,
`status` or `variant` (`{ type: "add"; by: number } | { type: "reset" }`, `x.status === "ok"`, `switch (a.type)`).
A boolean works too: `{ ok: true; value: number } | { ok: false; reason: string }`, with `ok`, `success` or `done`
(or one of the names above). Then `r.ok` is a `boolean`, `if (r.ok)`, `r.ok === false` and `!r.ok` check which it is, and a
literal needs `ok: true` written out. `console.log`, `JSON.stringify` and `JSON.parse` treat it as the boolean it is.
All the members of one union use the same name, and an interface may have only one tag: a second
single-literal property of those names is an ordinary text field. A property of another name with one literal
type (`ok: true`, `mode: "fast"`) is an ordinary field too, which does not tell members apart. A property named
`type` with a type such as `string` or `"a" | "b"` is an ordinary field as well.

```ts
interface Circle {
  kind: "circle";
  name: string;
  radius: number;
}

interface Square {
  kind: "square";
  name: string;
  side: number;
}

type Shape = Circle | Square;

function area(shape: Shape): number {
  switch (shape.kind) {
    case "circle":
      return 3.14159 * shape.radius * shape.radius;
    case "square":
      return shape.side * shape.side;
  }
}
```

```rust
/// `Circle | Square`
#[derive(Clone)]
enum Shape {
    Circle(Rc<Circle>),
    Square(Rc<Square>),
}

struct Circle {
    name: Field<Str>,
    radius: Cell<f64>,
}

fn area(shape: Shape) -> f64 {
    match shape {
        Shape::Circle(_) => {
            return 3.14159 * shape.as_Circle().radius.get() * shape.as_Circle().radius.get();
        }
        Shape::Square(_) => {
            return shape.as_Square().side.get() * shape.as_Square().side.get();
        }
    }
}
```

| TS | Rust |
|---|---|
| `type Shape = Circle \| Square` | `enum Shape`, one variant for each member |
| `kind: "circle"` | not stored: the variant says which it is |
| `{ kind: "circle", ... }` as a `Shape` | `Shape::Circle(Rc::new(Circle { ... }))` |
| `shape.kind === "circle"` | `matches!(shape, Shape::Circle(_))` |
| a checked variable | `shape.as_Circle()`, which lends the object |
| a property every member has | a method on the `enum`: `shape.get_name()` |
| `switch (shape.kind)` | `match shape` |
| `"radius" in shape` | `matches!(shape, Shape::Circle(_))`, for a union whose members have no `kind` |

- Members with no `kind` at all can be told apart by `"radius" in shape`, which needs a
  property that exactly one member has and does not make optional (an optional one may be
  missing and still be the member, so `in` proves nothing). A literal is the member whose
  properties it writes. `JSON.parse` cannot make such a union, and a union cannot mix members with
  and without a `kind`.
- Each member is an interface or object type with its own `kind: "..."`. Classes
  cannot be members yet.
- An object literal for a union needs its `kind` written as a string.
- A property can be read without a check if **every** member has it with the same
  type. Changing one needs a check first.
- `kind` cannot be changed.
- **`switch`** on a union is written `switch (variable.kind)`. Cases may share a body
  (`case "a": case "b":`). Each body must end with `break`, `return` or
  `continue`, except the last, and `default` comes last. A function may end with
  a `switch` that covers every `kind` and returns from each case.
- `break` leaves the `switch`, and `continue` goes on with the loop around it, as
  in TypeScript.
- Not yet: comparing two union values with `===`, and `switch` on numbers.

A union may contain itself, such as a list or a syntax tree. A field that leads
back to its owner becomes a `Chained`, so that a list of a million items is freed
without overflowing the stack.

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
  `map`, `find` and `findIndex` **stop**: JS would produce holes or pass
  `undefined`.
- A check cannot narrow a variable that an arrow function assigns, because any
  call might set it back to `null`. Copy it into a `const` first.
- A function written inside a function (`function go(k: number): number { ... go(k - 1) }`) and an arrow
  function that calls itself (`const f = (k: number): number => ... f(k - 1)`) are kept in a variable
  that the closure refers to. When the function is only ever called (`go(x)`), never used as a value
  (`return go`, `arr.map(go)`), its handle to itself is weak, so nothing leaks. If it is used as a value, each
  call of the enclosing function makes a reference cycle that is **never freed** (the same leak as a function
  stored in what it captures, below). They need written types, and are only there from their declaration on: JavaScript lifts a function to the top of its
  block, which tsrs does not, so a call above it is an error, and so is one function that calls
  another declared below it. For recursion that runs often, declare a top-level function.
- **Memory leak:** a function stored inside something it captures, such as
  `this.onClick = (): void => { this.count++; }`, is never freed.
- Exported functions cannot take or return functions.
- Not yet: `function` expressions, generic nested functions and `?` parameters of arrow functions.

## The page

A part of the DOM works, under its real names. Two examples:
[examples/counter.ts](examples/counter.ts) and a to-do list,
[examples/todo.ts](examples/todo.ts).

```sh
cargo tsrs serve examples/todo.ts      # open http://127.0.0.1:8080
```

The generated page runs an exported `main(): void` when it loads. `main` can
build its interface inside `<div id="app">`.

```ts
const input: HTMLInputElement = document.createElement("input");
input.addEventListener("keydown", (event: KeyboardEvent): void => {
  if (event.key === "Enter") {
    list.add(input.value);
    input.value = "";
    allow(button, input);
  }
});
```

```rust
let input: HTMLInputElement = __web::create_element(&Str::ascii("input"));
input.on_keydown({
    let list = Rc::clone(&list);          // the listener keeps its own handles
    let input = input.clone();
    let button = button.clone();
    Rc::new(move |event: KeyboardEvent| {
        if event.key() == "Enter" {
            list.add(input.value());
            input.set_value(Str::ascii(""));
            allow(button.clone(), input.clone());
        }
    })
});
```

| TS | Rust | Notes |
|---|---|---|
| `HTMLElement` | `HTMLElement`, from the browser runtime | a shared handle to an element of the page |
| `HTMLInputElement` | another name for the same Rust type | only the checker tells them apart |
| `document.getElementById(id)` | `__web::get_element_by_id(&id)` | gives `Option<HTMLElement>` |
| `document.createElement(tag)` | `__web::create_element(&tag)` | an input when `"input"` is written there |
| `a.appendChild(b)`, `e.remove()` | `a.append_child(&b)`, `e.remove()` | `appendChild` returns nothing |
| `e.textContent`, `e.textContent = s` | `e.text_content()`, `e.set_text_content(s)` | the same for `className`, `id`, `value`, `checked` |
| `e.append(a, b)`, `e.prepend(a, b)`, `e.replaceChildren(a, b)` | `e.append_children(&[&a, &b])`, `prepend_children`, `replace_children` | any number of elements, also none (`replaceChildren()` empties it); an element that is in the page already moves. Not text: `e.append("x")` is refused, make an element or use `textContent` |
| `e.disabled`, `e.hidden` (read and write) | `e.disabled()`, `e.set_disabled(b)`, `hidden` | booleans, on any element (`tsc` knows which elements have them). `HTMLButtonElement`, `HTMLFormElement`, `HTMLDivElement`, `HTMLSpanElement`, `HTMLParagraphElement`, `HTMLAnchorElement`, `HTMLUListElement` and `HTMLLIElement` are other names for `HTMLElement` here, so none is checked against the actual tag (only `HTMLInputElement` is, and `value` and `checked` stay on it) |
| `e.children`, `e.childElementCount`, `e.firstElementChild`, `e.lastElementChild`, `e.nextElementSibling`, `e.previousElementSibling` | `e.children()`, `e.child_element_count()`, `e.first_element_child()`, ... | read only. `children` is an `HTMLElement[]` **of the elements at that moment**: JS gives a collection that follows the page, so a `children` kept in a variable does not see later changes (read it again). The others are `HTMLElement` or `null`, and a count is a `number` |
| `localStorage.getItem(k)`, `setItem(k, v)`, `removeItem(k)`, `clear()` (and `sessionStorage`) | `__web::storage_get(false, &k)` and so on | keys and values are texts; `getItem` gives `string | null`. A browser that refuses storage, or a full one, stops the program, as it throws in JS. Not supported: `length`, `key(i)`, `localStorage["k"]`, the `storage` event |
| `e.offsetWidth`, `offsetHeight`, `offsetTop`, `offsetLeft`, `clientWidth`, `clientHeight`, `scrollWidth`, `scrollHeight`, `scrollTop`, `scrollLeft` | `e.offset_width()` and so on | numbers, read only. Waiting text is written before the read, so the sizes match JS. An element that is in no page measures `0`. `scrollTop` and `scrollLeft` can be assigned with `=` (not `+=`: write `e.scrollTop = e.scrollTop + n`), which is a call out, and the browser clamps the value as in JS |
| `e.scrollIntoView()` | `e.scroll_into_view()` | no options object yet |
| `e.getBoundingClientRect()` | `e.bounding_rect()` (a `DOMRect`) | gives `DOMRect`, with `x`, `y`, `width`, `height`, `top`, `right`, `bottom`, `left` as numbers, read only. It is a copy of that moment (also in JS). Waiting text is written first. `toJSON()` is not supported |
| `e.insertAdjacentHTML(place, html)` | `e.insert_html(&place, html)` | `place` is one of `"beforebegin"`, `"afterbegin"`, `"beforeend"`, `"afterend"`; anything else stops the program, as JS throws. Like `innerHTML` it makes elements from text, so the listeners of what was there are not copied |
| `e.after(a, b)`, `e.before(a, b)` | `e.after_children(&[&a, &b])`, `before_children` | next to `e`, as `append` is inside it; nothing happens to an element with no parent. Elements only, as for `append` |
| `e.cloneNode(deep)` | `e.clone_node(deep)` | a copy that is in no page and has no listeners (as in JS); `deep` may be left out (`false`). It has the same type as `e`, so `as HTMLElement` is not needed, and is allowed |
| `document.body` | `__web::body()` | an element, never `null` |
| `e.innerHTML`, `e.innerHTML = html` | `e.inner_html()`, `e.set_inner_html(html)` | the page inside as text; `e.innerHTML = ""` clears an element, `+=` appends markup. A write goes through `call_out`, as the elements it replaces may run listeners; text still waiting to be written is written first |
| `e.getAttribute(n)` | `e.get_attribute(&n)` | gives `Option<Str>`: check for `null` |
| `e.setAttribute(n, v)`, `e.removeAttribute(n)` | `e.set_attribute(&n, v)`, `e.remove_attribute(&n)` | |
| `e.addEventListener("click", f)` | `e.on("click", f)` | `f` runs later, called by the browser |
| `... ("keydown", (event) => ...)` | `e.on_keydown(f)` | `f` receives the event |
| `a === b` | `a == b` | the very same element |
| `... ("submit", (event: SubmitEvent) => ...)` | `e.on_submit(f)` | for forms |
| `event.preventDefault()` | `event.prevent_default()` | on `keydown`, `keyup` and `submit` events |
| `event.key`, `shiftKey`, `ctrlKey`, `altKey`, `metaKey`, `repeat` | `event.key()`, `shift_key()`, ... | of a `keydown` or `keyup` event |
| `e.focus()`, `e.blur()` | `e.focus()`, `e.blur()` | run `focus` and `blur` listeners at once |
| `window.setTimeout(f, ms)`, `globalThis.setInterval(f, ms)` | the same | `window.` or `globalThis.` in front of a timer function changes nothing; no other member of `window` is supported yet |
| `setTimeout(f, ms)`, `setInterval(f, ms)` | `__web::set_timeout(f, ms)`, `set_interval` | give a `number`; `f` is any `() => void` |
| `clearTimeout(id)`, `clearInterval(id)` | `__web::clear_timeout(id)`, `clear_interval` | |
| `document.querySelector(s)`, `e.querySelector(s)` | `__web::query_selector(&s)`, `e.query_selector(&s)` | gives `Option<HTMLElement>` |
| `Array.from(document.querySelectorAll(s))`, `for (const e of ...)` | `__web::query_selector_all(&s)` | gives `Array<HTMLElement>` |
| `e.parentElement` | `e.parent_element()` | gives `Option<HTMLElement>`; cannot be assigned |
| `e.closest(s)`, `e.matches(s)` | `e.closest(&s)`, `e.matches(&s)` | `closest<HTMLInputElement>(s)` stops if something else is found |
| `e.classList.add(a, b)`, `remove` | `e.add_classes(&[&a, &b])`, `remove_classes` | |
| `e.classList.toggle(c)`, `toggle(c, on)`, `contains(c)` | `toggle_class`, `force_class`, `has_class` | |
| `e.style.color`, `e.style.color = v` | `e.style(&name)`, `e.set_style(&name, &v)` | common properties |
| `e.style.setProperty(n, v)`, `getPropertyValue`, `removeProperty` | `set_style_property`, `style_property`, `remove_style_property` | any CSS name |

The runtime is [crates/rt-web/src/web](crates/rt-web/src/web), built on
[`web-sys`](https://crates.io/crates/web-sys), and copied into every build that
uses the page.

**Rules and limits**

- Listeners: `click`, `dblclick`, `input`, `change`, `keydown`, `keyup`,
  `submit`, `focus`, `blur`, `mouseenter` and `mouseleave`, with the name written
  in place. The listener must be an arrow function written there too: JavaScript
  adds one function only once however often it is passed, which tsrs function
  values cannot imitate.
- Only `keydown`, `keyup` and `submit` listeners can take the event. A keyboard
  event offers `key`, the five properties above and `preventDefault()`, a
  `submit` event `preventDefault()`. Without that call, sending a form leaves the
  page. Other listeners cannot ask what was clicked: give each element its own.
- A timer set before the program stopped never runs afterwards, and a stop inside
  a timer is a stop like any other. Finished and cancelled timers are freed: in
  headless Chrome, Wasm memory stayed at 5 MB over 30,000 of each.
- `value` and `checked` need an `HTMLInputElement`. `createElement("input")`
  gives one, and so does `querySelector` where an input is wanted, which is how an
  input written in your own HTML is reached:
  `const name: HTMLInputElement | null = document.querySelector("#name");`. If
  what is found is not an `<input>`, the program **stops**. An input can be used
  wherever an element is wanted. [`as HTMLInputElement`](#-and-as) works too, as
  in `document.getElementById("name") as HTMLInputElement`.
- JavaScript's `querySelectorAll` does not give an array, so it can only be used
  in `Array.from(...)`, `[...]` or `for ... of`. TypeScript calls what it finds
  `Element`: write `querySelectorAll<HTMLElement>(s)` to satisfy it, or
  `<HTMLInputElement>` for inputs, which stops the program if one is something
  else.
- `querySelector` and `querySelectorAll` stop the program on a selector that is
  not valid, and
  `classList` on a class name that is empty or has a space.
- `classList` and `style` can only be used at once: they cannot be stored or
  passed on. After a dot, `style` knows about 60 common properties and rejects
  others; use `setProperty` for the rest.
- Not yet: `children` (use `querySelectorAll(":scope > *")`), other events and
  other properties of events.
- Exported functions cannot take or return elements.
- Listeners can interrupt each other, as in JS: removing, moving or replacing an
  element that has the focus runs its `blur` and `change` listeners at once, in
  the middle of your code.

**Elements that a listener holds.** A listener in the page holds the elements it
uses, and the element it is on holds the listener. Rust's handle to an element
counts as a use for JavaScript, so a part of the page whose listener held it was
never freed, also after it was removed (JavaScript would free it). A listener that
is written out in `addEventListener(..., () => { ... })` now holds the elements it
takes from around it **weakly**, makes them strong again each time it runs, and the
element it is on holds them for it, where JavaScript can see:

```ts
const row = document.createElement("li");
remove.addEventListener("click", (): void => {
  row.remove();                 // `row` is held weakly by this closure
});
```

```rust
{ let __target = &remove;
  __target.on("click", {
      let row = row.downgrade();            // a JavaScript `WeakRef`
      Rc::new(move || {
          let row = row.upgrade();          // there whenever the listener runs
          row.remove();
      })
  });
  __target.keep(&row); }                    // `remove` holds `row`, in JavaScript
```

If a listener can run at all, the element it is on is alive, and so is what it
holds. When nothing else holds the part of the page, JavaScript frees all of it, the
listener and its closure too. The same holds for an element that nothing but the
listener holds (not in the page at all) and for an input that reads its own `value`.

Measured in headless Chrome (`tests/dom/rows.ts`), after adding and removing
rows, with the garbage collector run:

| What a row's listener holds | DOM nodes kept per 10,000 removed rows, before | now |
|---|---|---|
| the row itself | 30,000 | 0 |
| another element in the row | 40,000 | 0 |
| an input that reads its own value | kept | 0 |
| only the row's `id` | 0 | 0 |

- Only elements captured **directly** are held weakly: a variable of type
  `HTMLElement` or `HTMLInputElement` that nothing assigns to, used in an arrow
  function written in the call. A listener kept in a variable and added to several
  elements, one that reaches an element through `this` or through an object's
  field, and the closures of timers still hold strongly. For those, holding an `id`
  and looking the element up still works, and is what the to-do example does.
- `Rc` and `WeakRef`: a `WeakRef` is JavaScript's pointer that does not keep its
  target alive, and `.deref()` gives it back or `undefined`; `upgrade` is the same,
  and stops the program if the element is gone, which cannot happen while the
  listener runs.

**Delayed text.** `textContent` is written to the page when something else needs
the page, or when the call ends. Assigning one element many times in a row writes
once. In a program that listens for `blur` or `change`, an element that has
elements inside is written at once, since removing them can run a listener. The
program sees the same results as in JS: browser tests run the same source both
ways and compare the page. Two differences remain. Code watching the
page from outside, such as a `MutationObserver`, sees fewer changes. And if the
engine cuts a call off (too many nested calls), its last assignment may be
missing.

**Speed.** Do not expect DOM work to be faster than in plain JS. Every operation
crosses between Wasm and JavaScript, and strings are copied. See
[the DOM measurements](#dom).

**When a program with a page stops**, its listeners are switched off, because the
memory they use is damaged. The generated page shows the report and a button that
loads the page again. In your own page, watch `console.error` for messages that
start with `tsrs stopped`. Exported functions keep working, on a fresh instance
that knows nothing of the old one's state.

While testing this we found that `wasm-bindgen` 0.2.130 does not protect old
listeners itself: the first click on one after the instance was marked for
replacement ran old data on the new instance and failed with
`memory access out of bounds`. tsrs therefore checks in JavaScript, before
calling into Wasm, that the instance a listener belongs to is still in use.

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

The module recovers from each of these:

| Case | What happens |
|---|---|
| Endless recursion over numbers, `i32` and booleans using `+ - * %` | `RangeError` from the JS engine |
| Endless recursion that involves strings, arrays, objects, functions, `/` or `toI32` | `recursion is too deep` with a line, or `RangeError` |
| Pushing to an array until memory runs out | `capacity overflow`, without a line |
| Running out of memory in other ways | a `RuntimeError` with no report |

The second kind keeps values on a stack inside the Wasm memory. Overflowing that
used to break the module for good, so those functions start with
`__stack_check()`. Functions of the first kind are spared its cost, which was
about 1.5x on `fib`.

JS engines allow only some thousands of nested calls, here as in plain JS. Their
limit may cut off a call while it is reporting why it stopped, and Rust can then
report nothing more in that instance. So `__stack_check()` asks for a fresh
instance before it stops. Other errors cannot ask for one, and a stop just short of the
engine's limit can be cut off in three places:

1. **Before it starts** (inside the standard library's own panic code, or the
   program's own recursion): there is no stop to report, only the engine's `RangeError`,
   as for any call that goes too deep. The next call works.
2. **After the hook began**, while it formats the report or calls `console.error`. The
   hook keeps the report first (and, before anything else, the line) and the next call
   shows it when it starts (`report_pending`), when there is room again.
3. **Inside the standard library's "panic in progress" code**, which leaves the instance
   marked as busy, so that any later stop of it would be silent. The next call sees
   this (`std::thread::panicking()` is true at its start, which never happens on a
   healthy instance), shows what was kept, and **refuses to run**: it throws
   `tsrs stopped: an earlier stop was cut off by the engine's limit on nested calls, so
   this call was not run: call again`. The call after that has a fresh instance.

Before this, 34 of 61 pairs of stops at the small stack sizes (150 and 300 KB, which is
what a call made from deep inside other code has) lost their report, and 31 of the
second calls were silent; now no stop is silent (`tests/run/stack_edge.mjs`). A page
program's listeners have their own report from the JavaScript side.

**Calls that are cut off.** When the engine ends a call with `RangeError`, or
memory runs out inside Wasm, Rust gets no chance to clean up, and the memory the
call held stays taken. Before this was handled, a module broke for good after
about 130 such calls holding 32 MB each. Now every exported function records that
it is running:

```rust
pub fn enter() {
    IN_CALL.with(|in_call| {
        // Still set: the previous call never reached `leave`.
        if in_call.replace(true) {
            wasm_bindgen::handler::schedule_reinit();
        }
        std::hint::black_box(in_call);
    });
}
```

The call that finds the flag still set runs on the old instance, and the one after
it gets a fresh one, so cut-off calls cannot pile up. If memory is completely
full, that one call in between can still fail. A tiny function called 100 million
times showed no measurable extra cost (about 5.7 ns
per call before and after). In programs
that use the page, calls can overlap, since the DOM may call back into Wasm while
Wasm waits for it. Those programs count the calls under way instead
(`enter` and `leave` in the browser runtime).

**Long chains.** Rust frees an object's fields while freeing the object, which
overflowed the stack for a chain of 20,000 links. Types that can refer to
themselves now free their chains without deep recursion, and a chain of a million
works, including chains that go through a union. The same applies to chains of closures that capture each other: without
the runtime's `Captured` wrapper, freeing 10,000 of them overflowed the stack and
could break the module. **Calling** a chain is still limited by the engine, to
between 10,000 and 20,000 links in Node, much as in plain JS. Objects and
functions in a **cycle** are freed between calls by the [cycle collector](#cycles),
except for a cycle through a function value.

## `enum`

```ts
enum Color { Red, Green = 5, Blue }       // 0, 5, 6
enum Dir { Up = "UP", Down = "DOWN" }
const c: Color = Color.Blue;
const name: string = Color[c];            // "Blue"
```

```rust
let c: i32 = 6;                           // a numeric enum is an `i32`, a text enum a `Str`
let name: Str = __enum_name_Color(f64::from(c)).expect("a member of the enum");
```

An enum is a type whose values are numbers or texts that have names. In JavaScript
`Color.Red` is the number `0`, so that is what it is here: the checker tells an enum from a
plain number, and Rust sees an `i32` (or a string for a text enum). As in TypeScript:

- Numbers count on from the last value (`Blue` is 6 after `Green = 5`); a text enum needs
  a text for every member. `const enum` is the same. A value is a whole number in the range of an
  `i32`, a negative one too, or a text written out: not `1 + 1`.
- An enum member is a number or a text where one is wanted (`n = c`, `c + 1`, `c | Flag.Write`,
  `` `${c}` ``, `"UP" + d`), and `===`, `<` and `switch` work on them. A `switch` on a text enum
  with all its members and no `default` is complete, as for a union of texts.
- **Reverse lookup:** `Color[c]` is the name of the member that has the value: a `string` for a
  member and for a number written out that a member has (`Color[1]`, `Color[10]`), and a
  `string | undefined` for any other number (`Color[7]`, `Color[n]`), as in JS. A text enum has
  none (`Dir[d]` is an error, as in TS).
- Two enums cannot be compared (`Color.Red === Shape.Circle`), nor a text enum with other text
  (`d === "UP"`); both are errors in TS too.
- Enums work as `Map` and `Set` keys, in arrays and objects, and are printed as what they are:
  `console.log(Color.Green)` shows `5`.

**Differences from TypeScript.** A plain `number` is not assignable to an enum type here
(`const c: Color = n` is an error, where `tsc` accepts it for a numeric enum): an enum could
then hold a value that is no member, and `Color[c]` and `switch` would no longer be complete.
Make a member with `Color.Green`. A file other than the one being built may
`export enum` and another may `import { Color }` it (or `import type`, which allows the type
only, as for a class); the file being built cannot export one to JavaScript yet. Also not yet:
computed members (`A = f()`), the enum as an object
(`Object.keys(Color)`, `typeof Color`), and `declare enum`.

**As the key of a `Record`.** `Record<Color, string>` has one key for the value of each
member, all required, as in TS (`{ [P in Color]: string }`). The object is written with the
members as computed keys, `{ [Color.Red]: "r", [Color.Green]: "g", [Color.Blue]: "b" }`, and
read with `labels[c]` or `labels[Color.Red]`; `labels[c] += "!"` works, and `delete` is an
error. The properties are named by the values (`"0"`, `"5"`, `"6"`, or `"UP"`), so `labels.Red`
is an error, as in TS, and `Object.keys(labels)` lists the values.

## Cycles

JavaScript frees objects that only refer to each other. Rust's `Rc` counts the
references to an object and frees it at zero, so two objects that refer to each
other keep each other alive for ever:

```ts
const root: Tree = { depth: 0, parent: null, children: [] };
const child: Tree = { depth: 1, parent: root, children: [] };
root.children.push(child);   // root -> child, and child.parent -> root
```

Without a collector, 4,000 trees of 364 nodes like this took Wasm memory from 1.1
MB to 101 MB (about 70 bytes a node), and without the `parent` link it stayed at
1.1 MB (`bench/cycles.mjs`).

**How it works.** The types that can refer to themselves through their fields are
found at build time; their objects are registered when made (`__rt::register`).
When a call from JavaScript ends, and many have been made, `__rt::collect_if_needed`
may run `collect`, as CPython's collector does: for each registered object it
starts from its count, subtracts the references that come from other registered
objects (and from the arrays and maps between them), and what is left over is held
from outside, by a variable, a closure or the page. Those objects and everything
they reach stay. The rest only refers to itself, and clearing its `null`-able,
array and map fields lets `Rc` free it.

```rust
impl __rt::Trace for Tree {                 // which objects it holds
    fn trace(&self, visit: &mut dyn __rt::Visit) {
        __rt::Trace::trace(&self.parent, visit);
        __rt::Trace::trace(&self.children, visit);
    }
}
impl __rt::Collect for Tree {               // how to let go of them
    fn clear(&self) { self.parent.clear(); self.children.clear(); }
}
```

| Rust | Meaning | TS comparison |
|---|---|---|
| `Rc<T>` | a shared pointer with a count | a reference, freed when the count is 0 |
| `trait Trace` | says which objects a value holds | a method that lists a value's references |
| `dyn Visit` | "any type that has `edge`": what the collector does at each reference | a callback interface |

- **Safe by counting.** A function value is never looked into, but what it holds has
  a count that no traced reference explains, so it counts as held from outside.
  Nothing in use is freed, and a cycle through a closure stays.
- **Between calls only.** A call that builds a million cyclic objects holds them all
  until it ends: in `bench/cycles.mjs`, 364,000 objects in one call peak at 56 MB,
  and memory then stays flat for as many calls as you like.
- **Cost.** An object of a type that can refer to itself costs about 7 ns more to
  make and a 16-byte registry entry until it is freed. On `examples/objects.ts`
  `buildTrees` this was +10% (146 to 162 ms), and on a linked list of 100,000
  nodes built 100 times (`walkList`) +40% (239 to 336 ms). A type that cannot refer
  to itself pays nothing. The registry is cleaned of freed objects each time it
  doubles, and a full collection runs only when as many registered objects are
  still alive as the last one left.
- **Limits.** A field that is never `null` cannot be cleared, so a cycle made only
  of such fields is kept; so is any cycle through a function value or a `Chained`
  union field. The collector reads fields, so it runs only when no call is half done.
- **Maps, sets and records** can be part of a cycle (`tests/run/cycles_maps.ts`: a
  `Map`, a `Record` and a `Set` that hold the same children and a parent), and are
  freed like the rest.
- **Pages.** `__web::leave` runs the collector whenever the outermost call ends, so a
  click, a timer or an export all count. What a listener holds is held from
  outside, so a tree that only listeners refer to stays whole
  (`tests/dom/cycles.ts`: 40 clicks make 484,000 cyclic objects and memory grows by
  0.0 MB, and the held tree still reads `40 3`).

## `WeakRef`

A pointer that does not keep its target alive: the way to say "this is a back link"
and the cure for the cycles that the collector cannot free.

```ts
interface Tree { depth: i32; parent: WeakRef<Tree> | null; children: Tree[]; }

const child: Tree = { depth: 1, parent: new WeakRef(root), children: [] };
const up: Tree | undefined = child.parent?.deref();   // `undefined` once nothing holds root
```

```rust
parent: Field<Option<std::rc::Weak<Tree>>>,           // Weak: a pointer that does not count
let link = Some(Rc::downgrade(&root));                // new WeakRef(root)
let up: Option<Rc<Tree>> = link.upgrade();            // weak.deref()
```

| TS | Rust | Notes |
|---|---|---|
| `WeakRef<T>` | `std::rc::Weak<T>`, or `WeakElement` for an element | `T` is an object or an `HTMLElement` or `HTMLInputElement` |
| `new WeakRef(x)`, `new WeakRef<T>(x)` | `Rc::downgrade(&x)`, or `x.downgrade()` | |
| `w.deref()` | `w.upgrade()`, or `w.try_upgrade()` | a `T \| undefined` |

- **No cycle, no cost.** A `WeakRef` is not a reference that counts, so a type that only
  comes back to itself through one is not registered with the [cycle collector](#cycles)
  (`Leaf` and `Owner` in `tests/run/weak_refs.ts`). `Tree` above is still registered,
  because `children` makes it recursive, but its trees leave no cycle for the collector
  to find, and memory stays flat (`weak_refs_leave_no_cycle`).
- **For what the collector cannot free:** a cycle through a closure (the closure holds a
  `WeakRef` and calls `deref()`), and what a listener holds [through `this`, an object or
  a timer](#elements-that-a-listener-holds): an object that holds a
  `WeakRef<HTMLElement>` keeps no part of the page alive (`tests/dom/rows.ts`).
- **One difference from JavaScript.** JavaScript may keep returning the target after
  the last strong reference is gone, until its garbage collector runs. Here `deref()`
  is `undefined` as soon as the last strong reference is dropped. A program that checks
  for `undefined`, as `tsc` makes you, works in both.
- Not supported: `WeakRef` of a string, number or array, `FinalizationRegistry`, and
  `WeakMap` or `WeakSet`. A `WeakRef` cannot be printed or compared with `===`.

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

- Not yet: other integer types, `bigint`, typed arrays, and some array and string
  methods. Regular expressions, `Date`, `JSON`, `keys` of an array and `codePointAt` are done. For
  imports, see [Programs of more than one
  file](#programs-of-more-than-one-file).
- A `throw` inside an arrow function is not caught by a
  `try` in its caller (a getter or setter is: it passes errors on like a method): the program stops, with the line of the `throw` (see
  [`try` and `catch`](#try-and-catch)).
- Some names cannot be exported (such as `wasm`, `fetch` or `memory`) because
  they would break the JS loader.
- Very deep recursion overflows the stack in both JS and Wasm. See
  [When a program stops](#when-a-program-stops).

## Performance

Plain JS (the same `.ts` file, run by Node) against the generated Wasm.
Apple M3 Pro, Node 26.13.1, rustc 1.100.0, measured 2026-12-03. Median of 7
runs after 2 warm-up runs, minimum and maximum in brackets.

*The 2026-12-02 table and a run on 12-03 before the allocator below agreed within
the run-to-run spread of this machine, which is 10 to 20% from one hour to the
next (`walkList` took 117 ms on 12-02 and 148 to 153 ms on 12-03, for the same
build). The work from M72 to M78 changed no row.*

| Benchmark | Plain JS | tsrs Wasm | Result |
|---|---|---|---|
| `fib(40)` | 602 ms [601-604] | 230 ms [228-234] | Wasm 2.61x faster |
| `leibnizPi(500000000)` | 416 ms [416-417] | 297 ms [296-300] | Wasm 1.40x faster |
| `sumRemainders(200000000)` | 145 ms [145-147] | 140 ms [139-140] | Wasm 1.04x faster |
| `fibI32(40)` | 603 ms [601-669] | 282 ms [279-295] | Wasm 2.14x faster |
| `sumRemaindersI32(200000000)` | 145 ms [145-145] | 135 ms [135-136] | Wasm 1.07x faster |
| `sumArray(5000)` | 64 ms [64-71] | 35 ms [35-35] | Wasm 1.83x faster |
| `sieve(5000000)` | 59 ms [53-87] | 24 ms [24-24] | Wasm 2.48x faster |
| `sortNumbers(1000000)` | 75 ms [75-76] | 63 ms [63-63] | Wasm 1.19x faster |
| `multiplyMatrices(300)` | 36 ms [34-55] | 55 ms [55-55] | Wasm 1.53x slower |
| `moveParticles(1000)` | 13 ms [13-66] | 18 ms [17-18] | Wasm 1.34x slower |
| `addVectors(10000000)` | 47 ms [47-47] | 23 ms [23-24] | Wasm 2.07x faster |
| `buildTrees(10)` | 43 ms [43-44] | 45 ms [40-48] | Wasm 1.05x slower |
| `walkList(100)` | 28 ms [27-28] | 102 ms [102-103] | **Wasm 3.67x slower** |
| `buildText(10000000)` | 229 ms [216-320] | 62 ms [62-62] | Wasm 3.72x faster |
| `countLetters(2000)` | 20 ms [18-21] | 4 ms [4-4] | Wasm 4.48x faster |
| `formatNumbers(1000000)` | 27 ms [27-29] | 54 ms [54-54] | Wasm 1.96x slower |
| `pipeline(100000, 100)` | 141 ms [139-142] | 29 ms [29-29] | Wasm 4.86x faster |
| `sumWithForEach(100000, 200)` | 87 ms [86-148] | 14 ms [14-26] | Wasm 6.34x faster |
| `integrateParabola(50000000)` | 62 ms [62-149] | 34 ms [34-34] | Wasm 1.82x faster |
| `manyClosures(5000000)` | 16 ms [16-16] | 54 ms [54-54] | **Wasm 3.39x slower** |
| `sumMixed(100000, 200)` | 41 ms [22-159] | 15 ms [15-15] | Wasm 2.70x faster |
| `totalArea(1000, 20000)` | 55 ms [54-55] | 32 or 64 ms [32-64] | 1.70x faster, or 1.16x slower (see below) |
| `sumWaves(10000000)`: `sin` and `cos` | 145 ms [143-146] | 140 ms [138-140] | Wasm 1.04x faster |
| `distances(20000000)`: `sqrt`, `floor`, `min`, `max` | 31 ms [31-31] | 19 ms [19-20] | Wasm 1.59x faster |
| `powers(10000000)`: `x ** 0.5` | 8 ms [8-8] | 8 ms [7-8] | Wasm 1.03x faster |
| `searchText(2000)`: `indexOf` in a loop | 30 ms [30-31] | 17 ms [17-17] | Wasm 1.79x faster |
| `splitAndJoin(200)`: `split`, `toUpperCase` | 12 ms [12-12] | 4 ms [4-4] | Wasm 2.75x faster |
| `replaceText(1000)`: `replaceAll` | 34 ms [34-35] | 14 ms [14-14] | Wasm 2.39x faster |
| `sortScattered(10)`: sort 100,000 numbers | 199 ms [198-204] | 78 ms [78-79] | Wasm 2.54x faster |
| `sortEntries(10)`: sort 100,000 objects | 211 ms [211-227] | 127 ms [127-132] | Wasm 1.67x faster |
| `searchNumbers(20000)`: `indexOf`, `includes` | 44 ms [44-45] | 90 ms [90-90] | Wasm 2.03x slower |
| `copyAndJoin(1000)`: `slice`, `concat`, `join` | 64 ms [64-65] | 103 ms [102-106] | Wasm 1.60x slower |
| `countWords(100)`: count words in a `Map` | 12 ms [12-12] | 22 ms [22-22] | Wasm 1.83x slower |
| `churnSet(1000000)`: fill, ask and empty a `Set` | 59 ms [59-60] | 34 ms [33-34] | Wasm 1.77x faster |
| `walkMap(100)`: loop over a `Map` | 18 ms [16-57] | 9 ms [9-9] | Wasm 2.08x faster |
| `parseLines(200)`: `split` and `Number` | 23 ms [23-26] | 17 ms [17-17] | Wasm 1.41x faster |

- **The allocator.** Wasm builds serve blocks of up to 256 bytes from free lists, one
  per size (`rt-core/src/pool.rs`), where Rust's default `dlmalloc` spent about 11 ns
  on each allocation and free. `addVectors` went from 67 to 23 ms (from slower than
  JS to 2.2x faster), `walkList` from 140 to 120 (102 after the next point),
  `formatNumbers` from 68 to 55 and `parseLines` from 18 to 16. The price:
  `buildTrees`, which builds a tree of 130,000 objects and frees it again and
  again, went from 63 to 82 ms, because `dlmalloc` merges what is freed and gives
  the next tree its memory in the order it was made, while a free list gives it in
  the order it was freed. (It is 45 ms now; see the next point.) Memory use is the same
  (56 MB against 56.6 MB on `tests/run/cycles.ts`), except that a freed block can
  only be reused for a block of its own size class. It is the first `unsafe` code in
  the library; it is one file of about 60 lines that its tests call directly.
- **The registry of objects.** An object that can be in a cycle is noted in a list
  for the cycle collector. The list held a `Weak` reference, which kept the memory
  of a freed object from being used again until the list was cleaned. Now each
  such object holds its place in the list (`Slot`), and freeing the object empties
  that place at once, for the next object to fill. `buildTrees` went from 82 to 45
  ms and `walkList` from 120 to 102; of the 125 ms that `walkList` took, a run with
  the list switched off took 64. Each such object is 8 bytes larger. A collection
  takes the whole list out, so that its own tables do not grow memory, and makes it
  again, packed, afterwards.
- `powers` took 105 ms while `x ** 0.5` called `Math.pow` from Wasm each time.
- `sumMixed` reads a list of `number | string`, and `totalArea` runs a `switch`
  over a list of shapes 20 million times. Plain JS ranges widely on `sumMixed`,
  so treat that ratio as rough.
- Lending the rows (see [Arrays](#arrays)) took `multiplyMatrices` from 91 to 51
  ms. Each of its reads still checks the position and that the array is not being
  changed, which plain JS does not need.
- **M110**: a read of an item (`get`, `with_item`, `length`) no longer counts itself as a
  reader of the array (three writes to the array's borrow flag on each read); it only checks
  that nobody is writing, and stops if somebody is, as before. Measured on the Linux (WSL)
  machine with `--quick`, whose absolute numbers differ from the table above: `multiplyMatrices`
  went from 2.8x slower than plain JS to 1.7 to 2x faster, `sumArray` from 2.1x to 3.4x faster,
  `sieve` from 1.6x to 2.5x faster, `sortNumbers` from 1.2x to 1.8x faster and `moveParticles`
  from 1.5x slower to level. The rows that read no arrays did not move.
- `totalArea` takes 32 ms in some runs of Node and 64 ms in others, steadily
  within each: of five runs, three gave 32. The Wasm is the same. The cause has
  not been looked for.
- Searching a number array runs at about one comparison per processor cycle, and
  stayed there when items were taken eight at a time, also with Wasm SIMD
  enabled. JavaScript's `indexOf` compares several numbers at once. Doing that in
  Wasm needs SIMD written by hand, with `unsafe` Rust. Why sorting is faster has
  not been measured.
- Keeping short strings in place took `buildText` from 75 to 59 ms,
  `formatNumbers` from 118 to 67 ms, `splitAndJoin` from 13 to 4 ms and
  `parseLines` from 28 to 18 ms. Each string is now larger, 16 bytes against 8,
  so objects and arrays that hold strings take more memory, and the Wasm of
  `shapes.ts` grew by 3 kB.
- `formatNumbers` still allocates a string for each line.
- `walkList` in plain JS has varied from 28 to 67 ms between runs.
- A quicker hash took `countWords` from 57 to 36 ms and `churnSet` from 74 to
  33 ms. Hashing and comparing short strings without calling `memcpy` and
  `memcmp` took `countWords` further, from 34 to 22 ms (measured again after the
  rest of this table). Words are still hashed each time, while V8 keeps a
  string's hash with the string.

Printing costs much more than in JS, because each value is copied. With a
`console.log` that does nothing, 100,000 calls took 7 ms for a number and 82 to
90 ms for a small object with a label, against about 1 ms in JS. Printing a list
of 1,000 numbers took 20 µs. A real console adds its own time to both.

Moving a 1,000-character string into Wasm and back costs about 3.2 to 3.9 µs per call.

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
- `i32` is still faster on the `%` loop (136 ms against 209 ms) and gives array
  indexes a shortcut with no float arithmetic. On `fib` it made no useful
  difference.
- Array methods with callbacks do well: arrow functions written in place are
  built into the loop. `pipeline` has measured between 3x and 5x faster.
- **Creating** closures is slow next to V8, which allocates short-lived objects
  very cheaply. Calling one stored in a variable was not a problem in
  `integrateParabola`, though the compiler may be able to see which function it
  is there.
- Arrays of numbers are fast. Arrays inside arrays are not. In a hand-edited
  test, not copying the row handle on each access gained only about 6 ms of 98, so
  the main cause is still unknown.
- Code built around objects is somewhat slower than V8, which is highly tuned
  for them. Linked lists are the worst case. Plain JS has varied between runs
  (28 ms to 47 ms), so the ratio has ranged from 2.5x to 4.4x.
- Stack safety has a price. `buildTrees` went from about 51 ms to 63 ms with the
  recursion check and non-recursive freeing. Freeing a plain linked list with a
  generated loop was about 1.6x faster than the general method (110 ms against
  175 ms in a side test).
- Formatting numbers as text is slower. A string of more than 7 units takes two
  allocations in Wasm, while V8 keeps the text of recent numbers and joins strings
  lazily.

**Cost of overflow checks.** Measured by rebuilding the same generated code with
checks turned off:

| Benchmark | Checks on (default) | Checks off |
|---|---|---|
| `fibI32(40)` | 368-371 ms | 219-242 ms |
| `sumRemaindersI32(200000000)` | 146-147 ms | 140-143 ms |

So safety is nearly free in the loop and costs roughly 1.5x to 1.7x in the
recursive function.

These numbers are from Node. Other browsers' engines will differ.

### Arrays at the boundary

Exports that take arrays, plain JS against Wasm, **including the copies**. Another
machine from the table above: Intel i7-1185G7, Linux (WSL), Node 24.14.0. Two
runs of `node bench/exports.mjs`, which differed a lot, so each result is the
range of both.

| What the function does | 100 items | 100,000 items |
|---|---|---|
| adds the numbers up | about 4x **slower** | about 3x **slower** |
| changes every item, in place | 6-11x **slower** | 10-13x **slower** |
| returns a new array of squares | 2-3x **slower** | from equal to 2x faster |
| 200 steps of arithmetic for each item | equal | equal |
| adds up the lengths of strings | 50-80x **slower** | 140-170x **slower** |
| adds up numbers the program already holds: **no array passed** | 1.3x faster | equal |

"Equal" is within about 1.2x either way. Passing an array rarely pays off, and
strings are by far the worst: every character is copied in JavaScript, and a new
string is built in Rust for each item. **Where speed matters, keep the data in
Wasm** and pass numbers in and out.

M44 made passing numbers about 2-3x faster than in M43. Strings became 2-3x
faster for 100 items; for 100,000 the gain was smaller and the runs varied too
much to put a number on it. Most of the gain for numbers came from one thing: after the Wasm memory has grown, asking a
view of it for its length on every round of a JavaScript loop is slow.

The plain JS loops count items with an index. With `for ... of` it was about ten
times slower in this Node.

### DOM

Headless Chrome on the same machine, measured 2026-12-01. Median of 7 runs after 2
warm-up runs, minimum and maximum in brackets; the second of two runs. Layout and
painting are not counted.

| Benchmark | Plain JS | tsrs Wasm | Result |
|---|---|---|---|
| `sameElement(100000)`: one element's text, over and over | 15 ms [14-15] | 0.8 ms [0.7-0.8] | Wasm 19x faster, only thanks to delayed text |
| `twoElements(100000)`: two elements in turn | 12 ms [11-15] | 20 ms [20-21] | Wasm 1.7x slower |
| `createRows(20000)`: create, fill and append | 7.3 ms [7.2-8.9] | 10 ms [10-14] | Wasm 1.4x slower |
| `readText(100000)`: read a text just written | 1.6 ms [1.5-1.7] | 0.3 ms [0.2-0.5] | faster, but the page is never asked: not typical |
| `computeAndShow(100000000)`: arithmetic, few writes | 83 ms [80-87] | 80 ms [80-83] | equal |
| `attributes(100000)`: set and read an attribute | 5.6 ms [5.6-5.8] | 40 ms [39-41] | **Wasm 7x slower** |
| `inputValue(100000)`: set and read an input's value | 4.8 ms [4.7-4.9] | 27 ms [26-27] | **Wasm 6x slower** |
| `addAndRemove(20000)`: create, append and remove | 4.9 ms [4.8-5.0] | 13 ms [13-13] | **Wasm 2.7x slower** |
| 100,000 clicks on one listener | 80 ms [75-95] | 93 ms [92-98] | Wasm 1.2x slower |

Without delayed text, `sameElement` took 42 ms and `readText` 14 ms. Strings go
between the two sides as their UTF-16 units: JavaScript reads them from Wasm
memory with `String.fromCharCode`, and writes them there with `charCodeAt`. That
took `attributes` from 54 to 40 ms and the clicks from 120 to 93 ms. Attributes
and values are still slowest because strings are copied both ways. That per-call
cost is under a microsecond, which matters in loops, not in handling what a
person does.

Reproduce with `cargo tsrs build bench/dom.ts && node bench/dom.mjs`.

### Build times

Same machine, measured 2026-11-30.

| What is built | Release | Quick |
|---|---|---|
| The very first file (libraries are compiled) | 8.6 s | 9.3 s |
| Another file, using libraries already compiled | 0.5-2.4 s | 0.6-2.4 s |
| `shapes.ts` (small) after a change | 1.1 s | 0.4-0.5 s |
| A 2,000-line program after a change | 2.6 s | 1.8 s |

With `tsrs serve`, a change to the counter example reached the page in about 1
second. The libraries are compiled once for release and once for quick builds.
Before M7 every new file took 9 to 11 seconds, and each had its own 90 MB folder
of compiled libraries.

A quick build leaves out link-time optimization and `wasm-opt`. Run speed against
a release build, over the benchmarks above (`node bench/bench.mjs --quick`): most
were within 10%, some faster. `sumRemainders` was 1.31x slower, `manyClosures`
1.19x, and `totalArea` 2x, although that one varies between about 33 and 64 ms
even with unchanged code. A build without optimization would rebuild a little
sooner, but ran one benchmark 36x slower, so tsrs does not offer it.

Other `wasm-opt` levels (`-O3`, `-O4`, `-Os`, `-Oz`) gave the same speed and size
as the one `wasm-pack` uses, so release builds are unchanged.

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
- **Browser tests** (`tests/dom`, part of the run tests): DOM programs in
  headless Chrome, as plain JS and as Wasm, with the page compared after every
  step; and what stops do to a page. They need Google Chrome; set `CHROME` to its
  path if it is not at the macOS default.
- **Server test** (`tests/dom/serve.mjs`, part of the run tests): edits a file
  under `tsrs serve` and watches the page in headless Chrome.
- **Run tests** (`crates/cli/tests`): functions in `tests/run/*.ts` and
  `examples/fib.ts` are called in plain JS and in Wasm. Results must be
  identical, listed failures must stop with the expected message, and the module
  must keep working after running out of stack.
- **Runtime library** (`crates/rt-core`): `Str` and `Array` tested natively.
- **Random programs** ([tools/fuzz](tools/fuzz/README.md)): run by hand.

The slow tests build several programs at once. `cargo test -- --ignored` keeps
four folders in `target/tmp`, since Cargo lets one build at a time use a folder,
so a first run takes longer than later ones. `sweep.sh` runs four random tests at
once; `JOBS=2` makes that fewer, to use less memory.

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
crates/rt-web/      browser runtime: elements, listeners
crates/rt-console/  the runtime behind console
crates/rt-js/       strings and arrays to and from JavaScript
crates/cli/         the `tsrs` command
examples/           .ts programs, and m1-fib/ (hand-written Rust from M1)
tests/              snapshots, run tests and browser tests
bench/              JS vs Wasm benchmarks
tools/fuzz/         random-program tests
types/              declarations for editors, and a shim to run files in Node
docs/BRIEF.md       project brief and decisions
docs/STATUS.md      where the work stands, and setting up a machine
```

Each crate keeps its code in its own `src/` folder, in small files with one job
each. [docs/STRUCTURE.md](docs/STRUCTURE.md) says what is where.

## M1 example

`examples/m1-fib` is `fib` written by hand in Rust, without the compiler:

```sh
wasm-pack build examples/m1-fib --target web
python3 -m http.server 8080 --bind 127.0.0.1 --directory examples/m1-fib
```
