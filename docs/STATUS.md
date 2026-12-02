# Status and handover

Last updated 2026-12-01.

## Where the work stands

| Milestone | State |
|---|---|
| M1 hello Wasm | done |
| M2 functions end to end | done |
| M3 type checker, `i32` | done |
| M4 data: strings, arrays, objects, classes, `T \| null` | done |
| M5 closures, array methods, unions, `switch` | done |
| M6 browser and DOM runtime | done |
| M7 developer experience | done |
| M8 forms and lists: more of the DOM (added after the brief) | done |
| M9a `? :`, `Math`, `**` | done |
| M9b `console.log`, string methods | done |
| M9c array methods | done |
| M9d the other `console` methods | done |
| M10 each string literal made once | done |
| M11 faster powers, `split`, case changes, number text | done |
| M12a `querySelector`, `classList`, `style` | done |
| M12b timers, form `submit`, `preventDefault` | done |
| M13 listener leak and another allocator | looked at, put aside |
| M14 numbers and text | done |
| M15 top-level variables | done |
| M16 `splice`, `shift`, `unshift` | done |
| M17 bit operators, `do ... while`, `??=` and the like | done |
| M18 `at`, `charAt`, `substring`, `lastIndexOf`, `flat` | done |
| M19 `?.` | done |
| M20 `Map` and `Set` | done |
| M21 speed of maps and sets | done |
| M22 destructuring of objects and map pairs | done |
| M23 spread in array and object literals | done |
| M24 text unions and `switch` on a string | done |
| M25 default parameter values | done |
| M26 `flatMap`, `reduceRight`, `Array.from` and `querySelectorAll` | done |
| M27 faster short strings | done |
| M28 `throw new Error(...)` | done |
| M29 `findLast`, `parentElement`, `closest` and `matches` | done |
| M30 cleanup: one set for what generated files need | done |
| M31 more page events, `focus` and `blur` | done |
| M32 faster string keys | done |
| M33 looping over strings and array `entries()` | done |
| M34 random tests of the newer features, which found a bug in M33 | done |
| M35 `localeCompare` | done |
| M36 faster strings to and from JavaScript | done |
| M37 searching number arrays: looked at, nothing gained | done |
| M38 `T \| undefined`, optional properties and parameters | done |
| M39 `undefined` straight from `get`, `find`, `at` and `?.` | done |
| M40 exports that take and return `null` and `undefined` | done |
| M41 programs of more than one file | done |
| M42 the same names in different files | done |
| M43 exports that take and return arrays | done |
| M44 faster arrays, and top-level variables in loops | done |
| M45 variables without a type annotation | done |
| M46 faster loop counters | done |
| M47 `export const` functions | done |
| M48 `readonly` arrays | done |
| M49 destructured parameters | done |
| M50 `static` members of classes | done |
| M51 getters and setters | done |
| M52 `switch` on a number | done |
| M53 arrow functions without types | done |
| M54 any value as a condition | done |
| M55 `a \|\| b` values, `_` and `String(x)` | done |
| M56 destructuring arrays and defaults | done |
| M57 `!` and `as` | done |
| M58 optional calls, `**=`, `Date.now`, `performance.now` | done |
| M59 method syntax in interfaces and object literals | done |
| M60 reading inside items of arrays without a new handle | done |
| M61 `%` of a loop counter done on integers | done |
| M62 `push` and `unshift` with several items and `...` | done |
| M63 rest parameters and `...` in calls | done |
| M64 `Math.max(...list)` and `Math.min(...list)` | done |
| M65 more of `Math`: inverse and hyperbolic functions, `cbrt`, `log2`, `log1p`, `expm1`, `hypot`, constants | done |
| M66 `Array.from({ length: n }, (_, i) => ...)` | done |
| M67 `String.fromCharCode` | done |
| Native and server phase | not to be started until the author says so |

After M45 (on Linux x86-64, WSL) the fast tests, `cargo fmt`, `clippy` and `tsc`
were clean, all 45 end-to-end tests passed, and the random-program tests of
`DOM=1 sh tools/fuzz/sweep.sh 1` found nothing. Those tests write programs of one
file, with a type on every variable and no array exports, so M41 to M43 and M45
rest on the written tests. M44's rule for loops is reached by `gen_features.py`.
A probe of awkward programs during M41 found an older crash (a class field whose
first value read a variable of the top level), since fixed.

The server test had failed on a busy machine: it gave a rebuild 5 seconds, and
headless Chrome sometimes stayed on the page before when asked for a new one
(why is not known). It now waits longer and asks again.

Since then several builds run at once. All checks took about 8 minutes on that
machine, down from 19: the end-to-end tests about 130 s (279 s before) and
`DOM=1 sweep.sh 1` 350 s (858 s). The biggest single gain was a test of build
warnings, which had compiled the libraries from nothing for each program. A first
run of the end-to-end tests, with nothing compiled, takes longer.

After M67 (on macOS, Apple silicon) all fast and end-to-end tests, `cargo fmt`,
`clippy` and `tsc` were clean, and the random-program tests of
`DOM=1 sh tools/fuzz/sweep.sh 23` found nothing. M46 was also the first full run
of M40 to M45 on that machine, which passed before it was begun.

## How the work goes on

On 2026-12-01 the author asked for the recommended item to be picked and
implemented, one milestone after another, and on 2026-12-02 for the design
choices to be made without asking too, until they say stop. The goal is phase 1,
the browser. The native and server phase still waits for them.

## Next steps

The author chose to keep arrays as they are and turn to something else.
`Float64Array`, copied or shared, was put aside (see the decisions table).

The author has asked for each next item to be picked and built without waiting
for approval, toward phase 1 (see `.claude/memory/autonomous-milestones.md`).

The author paused the run after M67 and resumed it for M68 (`Record`,
`Object.keys`, `Object.values`) on 2026-12-02. They asked for TDD: write the
failing test first.

Next candidates, by how much everyday TypeScript meets them: `Object.entries`
(needs tuples) and printing a `Record`; `extends`; `enum`; generics;
`try`/`catch`; and speed: string
allocations, arrays across the boundary, DOM-heavy code.

Parameter properties (`constructor(private x: i32)`) are common too, but like
`enum`, Node's type stripping refuses them.

`enum` is common too, but Node 26 runs no file with one (its type stripping
refuses it, and the flag that translated it is gone), so tests could only compare
with a build by `tsc`.

Also rejected today, from a check of common TypeScript: generics, `try`/`catch`,
`async`, `extends`, methods in interfaces, `enum`, `Record`,
tuples, `JSON`, regular expressions, `Date`, `for ... in` and `Object.keys`.

Smaller gains still open: strings still cost one allocation each; a function with
a changeable array parameter that it never changes could be treated as
`readonly`.

`try`/`catch` changes how all the generated code looks, so it waits for the
author's choice. Ideas, roughly by how much a program is likely to want them:

- `T | null | undefined`; collections that hold `undefined`;
- keeping the hash of a string, for word counting, which is still 1.8x slower
  than JavaScript;
- `try`/`catch`, which needs errors to travel back through every function;
- `async` and `fetch`, which need a design of their own.

Looked at on 2026-12-01 and put aside, with the reasons in the decisions table:
the leak from listeners that hold their own elements, another memory allocator,
Wasm SIMD, which changed no benchmark beyond its spread, and searching number
arrays in groups, which gained nothing.

Possible later:

- `console.trace` naming the source line;
- speed: fewer allocations (long strings take two each), keeping the hash of a
  string, copying strings, linked lists, searching number arrays;
- an element's `children`, `event.target` and more events;
- passing strings to the console as the page now gets them;
- code cleanups left out of the refactoring: one shared walk of the syntax
  trees, the long scripts in `tools/fuzz/`;
- the native and server phase, only when the author asks for it. `pow` and
  `random` call JavaScript and need another way there.

## Open bugs (2026-12-02)

The author asked for these to be written down and then resolved one at a time,
test first (TDD). Fixed already: `sort` with an inconsistent comparison
(`array_timsort.rs`), `null` for a parameter with a default value, and the
`non_camel_case_types` warning for lowercase type names.

| # | Bug | Why it is open | Likely fix |
|---|---|---|---|
| B1 | **Fixed 2026-12-02.** `sin`, `cos`, `log`, `log10` and similar differed from V8 in the last digit | Rust's math library is not V8's | ported into `rt-core/src/v8_math/`; 7,902 calls match Node bit for bit |
| B2 | **Fixed 2026-12-02.** `toUpperCase`/`toLowerCase` differed from Node for 41 characters | Rust's Unicode is newer; Chrome 158 agrees with Node on all 41 (checked), not with Rust | those letters are left unchanged (`string_case_exceptions.rs`); 0 differences over every code point |
| B3 | **Measured 2026-12-02; not fixable from the generated Rust.** An ordinary stop (here `Math.abs(-2147483648)`) a few frames short of the engine's call limit loses its report: `RangeError`, no `tsrs stopped` line, and the call after it can fail without a report too | Calling `console.error` from Wasm needs about 34 frames of headroom; a trap also leaves the Wasm stack pointer deep, so the next call starts with little stack. With a fixed message and no `format!` the loss is the same (34 of 61), so the cost is the call into JS, not the message | Only a report made outside the deep stack would help: tsrs would have to wrap the exports in the JS it ships, catch the error and read a message that the panic hook stored in Wasm memory. Not done: it changes what tsrs ships to the page. `tools/fuzz/stack_edge.mjs` measures it |
| B4 | **Fixed 2026-12-02.** A top-level `let` could not be narrowed by a check | a function may change it between the check and the use | narrowed now until a call that runs the program's code, a `new`, a loop turn or a closure; 21 calls match JS; a getter or setter that changes a `let` is not seen |
| B5 | **Measured and made visible 2026-12-02; the restart itself stays.** After a stop the top-level variables start again, where JS would keep them (a program with `counter`, `label` and `history` went from `bumped 203 / 203 / 3` in JS to `bumped 1 / 1 / 1` in Wasm) | A stop is a Wasm trap, with no unwinding: leaked memory, a `RefCell` possibly still borrowed and a stack pointer left deep make the old instance untrustworthy | The report of a program without a page now ends with `(the top-level variables start again from their first values)`. Keeping some variables across the stop was rejected: it leaves a state that neither JS nor a fresh start has |
| B6 | **Mostly fixed 2026-12-02 (steps 1 and 2 of 3).** The runtime collector (`rt-core`, 10 tests) and the code generator (types that can reach themselves are registered, with `Trace`/`Collect` impls and a collection between calls) are done: memory after a warm-up call stays flat (0.0 MB over 3,100 further calls, where it grew 25 MB per 1,000 trees before) and what is kept is intact. Left: a cycle through a function value or a never-`null` field, which stays; step 3, a measured look at pages and `Map`/`Set` cycles. Cost: `buildTrees` +10%, `walkList` +40% Objects that refer to each other in a cycle are never freed. 4,000 small trees of 364 nodes with a `parent` link took Wasm memory from 1.1 MB to 101 MB (about 70 bytes per node, 25 MB per 1,000 trees); the same trees without the link stayed at 1.1 MB. A walk over every node costs 10 to 14 ns per node (100,000 nodes about 1.1 ms, 800,000 about 10 ms) | `Rc` counts never reach 0 in a cycle; no collector | `bench/cycles.mjs` measures it. Options (details in the BRIEF row): `WeakRef` links; a cycle collector by trial deletion; mark and sweep between exported calls, restricted to the types that can form a cycle, with a generation flag left in the header for later; leave it. Recommended: mark and sweep between calls, plus `WeakRef`. No collector can see inside a function value (`Rc<dyn Fn>`), so cycles through closures need `WeakRef` |
| B7 | A listener that holds an element of its own part of the page keeps that part alive after removal | the listener and the element point at each other | free the listener when its element is removed |

Not bugs, but in the same list: `console.log` of a `Record` is refused (it would
print as a `Map`); `Object.entries`, `delete r[k]` and `k in r` are not
supported; the language gaps and speed gaps below.

## Known limits and rough edges

The full list per feature is in the [README](../README.md). The ones most likely
to surprise:

- `Result`, `Option`, `Str`, `Rc` and other names the generated Rust uses cannot
  be type names.
- Classes cannot be union members, union values cannot be compared with `===`, and
  `switch` works only on `variable.kind`.
- Objects and functions that refer to each other in a cycle are never freed.
- Exports pass only numbers, booleans and strings, which one at a time may also
  be `null` or `undefined`, and arrays of these. Passing arrays is usually slower
  than plain JavaScript, and string arrays by far (see the README).
- An error just short of the engine's limit on nested calls (about 34 frames) may lose its report,
  and so may an error in the next call (see
  [stops](../README.md#running-out-of-stack-or-memory)). The stack check itself
  no longer causes the second.
- After a stop the top-level variables start again (the report says so).
- `console` shows properties in declaration order and functions without names,
  and `console.trace` shows Wasm frames, not source lines.
- `**` with an exponent other than 2 or 0.5 calls JavaScript.
- The page support is partial: no `children`; only keyboard and `submit`
  listeners receive an event, and a click listener cannot ask what was clicked.
- A listener that holds an element of its own part of the page keeps that part
  alive, also after removal. Holding an `id` instead avoids it, except for an
  input that reads its own value.
- DOM-heavy code is slower than plain JS (see [DOM](../README.md#dom)).
- `wasm-bindgen` 0.2.130 lets one old listener run on a replaced instance. tsrs
  guards against it in `rt-web`. Check again when upgrading; the author may want
  to report it upstream.
- The 41 letters that `toUpperCase` and `toLowerCase` leave alone (Rust's Unicode is
  newer than Node's and Chrome's) are a list to check again when any is upgraded,
  with `tools/fuzz/check_unicode.mjs`.
- Creating closures, walking linked lists and formatting numbers are much slower
  than plain JS (see [Performance](../README.md#performance)).
- Files cannot import each other in a circle unless a link of it is
  `import type`.
- What `rustc` says about generated code (a bug in tsrs) uses the made-up names,
  such as `__m2_helper`.
- A quick build is not a debug build: there are no Wasm source maps or debugger
  support.
- `__div` can be removed once `rustc` ships an LLVM with issue 246503 fixed.

## An untracked file that disappeared

`examples/hello.ts`, written by the author and never committed, was no longer in
the folder on 2026-11-30. Reconstructed from the Rust that was generated from it
(`greet` may have used `+` instead of a template literal):

```ts
export function greet(name: string): string {
  return `Hello, ${name}!`;
}

export function sum(n: i32): number {
  let total: number = 0;
  for (let i: i32 = 1; i <= n; i++) {
    total += i;
  }
  return total;
}
```

## Set up another machine

Developed on macOS (Apple silicon) with rustc and cargo 1.100.0, wasm-pack
0.15.1, Node 26.13.1, Python 3.9 and Google Chrome (`cargo test -- --ignored`
needs it; set `CHROME` if it is elsewhere). Crate versions are pinned in
`Cargo.toml` and `Cargo.lock`.

1. Clone. The remote uses `duyduc-dev.github.com`, an SSH host name of your own,
   so the new machine first needs it in `~/.ssh/config`:

   ```
   Host duyduc-dev.github.com
     HostName github.com
     User git
     IdentityFile ~/.ssh/<the key for that account>
     IdentitiesOnly yes
   ```

   ```sh
   git clone duyduc-dev.github.com:duyduc-dev/rustle.git
   ```

2. Keep email addresses out of commits. Git settings are not cloned, so run this
   in the new clone:

   ```sh
   git config user.name "<your name>"
   git config user.email ""
   ```

3. Install the tools (see the [README](../README.md#one-time-setup)), then check:

   ```sh
   rustup target add wasm32-unknown-unknown
   brew install wasm-pack
   cargo test
   cargo test -- --ignored
   ```

4. Point Claude Code's memory at the notes in the repository, wherever you
   cloned it: start `claude` in the folder, accept that you trust it, and type
   `/setup-memory`. Restart `claude` and say "continue".

`target/` and `build/` are not committed and are recreated by those commands.
[CLAUDE.md](../CLAUDE.md) imports the notes in `.claude/memory/`, so they are
read even without step 4; the step makes new notes go there too. Chat history
stays on the old machine.

## Checks before closing a milestone

1. `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings`, `cargo test`,
   `cargo test -- --ignored`, and `tsc`.
2. Snapshots of earlier examples change only when intended.
3. The [random-program tests](../tools/fuzz/README.md) for what changed
   (`sh tools/fuzz/sweep.sh` runs most of them). Break the new rule on purpose
   once, to see that a test notices.
4. A new example in headless Chrome (`tools/fuzz/page_check.mjs`, or `tests/dom`
   for pages that use the DOM).
5. `node bench/bench.mjs` (and `bench/dom.mjs`) if speed could have changed;
   report slowdowns.
6. Update the README, the decisions table and this file, then commit and push.
