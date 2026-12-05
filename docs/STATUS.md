# Status and handover

Last updated 2026-12-03.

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
| M68 `Record`, `Object.keys`, `Object.values` | done |
| M69 `Record` in full: number and fixed keys, `in`, `delete`, `Object.entries`, printing | done |
| M70 `enum` (numeric and text), as the key of a `Record`; not yet exported or imported | done |
| M71 `try`/`catch`, `Error`, `instanceof`; no `finally`, and an error reaches a JS caller only as a stop | done |
| M72 (not a numbered step) from a larger test program: a field with a plain value needs no type (`position = 0`); `union as Member`; a string narrowed by `===`, `||` and `switch` to its texts; `record[key] += v`; `list[i]` is `undefined` past the end where `T \| undefined` is expected | done |
| M73 an error thrown in a method reaches a `try` in its caller (found with a recursive-descent parser) | done |
| M74 parameter properties (`constructor(private x: T)`), made in the frontend into a field and a first statement `this.x = x` | done |
| M75 `new Map([[key, value], ...])` with the pairs written out | done |
| M76 `finally` (a new statement around the `try`; a `return` inside runs it first) | done |
| M77 an error thrown in a constructor reaches the `try` around `new` | done |
| M79 a pool allocator for small blocks in Wasm builds (`rt-core/src/pool.rs`): `addVectors` 67 to 23 ms, `walkList` 140 to 120, `formatNumbers` 68 to 55; `buildTrees` 63 to 82 (see the decisions table) | done |
| M80 the cycle registry keeps a place per object (`Slot`), emptied when the object is freed: `buildTrees` 82 to 45 ms, `walkList` 120 to 102 | done |
| M81 `for (const key in record)`, for a `Record` only: the same as a loop over `Object.keys` | done |
| M82 tuples `[A, B]` of two to four items: literal, constant-index read and write, destructuring, `for (const [a, b] of pairs)`, `console.log` | done |
| M83 generic functions `function f<T>(...)`: each set of types a call works out gets a copy of the function | done |
| M84 generic classes and interfaces `Stack<T>`, `Pair<A, B>`: a copy for each set of types | done |
| M85 `implements`: an interface with methods that classes implement is a trait; values are `Rc<dyn Trait>` | done |
| M86 interface `extends`: parents' members, supertraits, literals and writes through trait objects | done |
| M87 class `extends`: `super(...)`, `super.m()`, overriding, `protected`; a base class is also an interface | done |
| M88 `JSON.stringify` (value, or value `null` indent), through the console copier | done |
| M91 `Date` (`new Date`, `Date.now`, getters, `toISOString`), through the host | done |
| M90 regular expressions (`RegExp`, `test`, `replace`, `replaceAll`, `split`, `match`, `search`), through the host | done |
| M89 `JSON.parse` typed by the declared type, checked, with catchable `SyntaxError` and `TypeError` | done |
| M92 `export enum` and importing one between files (not from the file being built); a text enum variable is cloned like a string | done |
| M93 `abstract` classes and methods: an interface with no class behind it written out; subclasses must implement; `new` is refused | done |
| M94 `instanceof` with the classes of the program, on interfaces and base classes: narrows the variable inside the `if` | done |
| M95 `Date` setters (`setTime`, `setFullYear` ... `setMilliseconds` and the `setUTC...` forms) | done |
| M96 `new Date(year, month, ...)` with two to seven numbers | done |
| M97 `Date.UTC` and `Date.parse` | done |
| M98 abstract properties (`abstract x: number;`) | done |
| M99 `JSON.parse` of unions (objects told apart by `kind`, and `number`/`string`/`boolean` unions) | done |
| M100 `new Box(1)`: the types of a generic class are worked out from the arguments or the type wanted | done |
| M101 generic methods (`map<U>(...)`): a copy of the method per set of types a call gives | done |
| M102 explicit type arguments at method calls (`u.make<string>()`) | done |
| M103 constraints on type parameters of functions and methods (`T extends Named`) | done |
| M104 generic `type` aliases (`type Maybe<T> = T | null`) | done |
| M105 unions of objects with generic members (`type Result<T> = Ok<T> | Err`) | done |
| M106 a `throw` in a getter or setter reaches the caller's `try` (it already did; now tested and documented). Arrow functions still stop | done |
| M107 `JSON.parse` of tuples, enums and texts such as `"a" | "b"` | done |
| M108 `Date` as text (`toString`, `toLocale...String`) and compared with `<` | done |
| M109 printing a `Date` with `console.log` and `JSON.stringify` | done |
| M110 faster array reads: no reader count on `get`, `with_item`, `length` (`multiplyMatrices` 2.8x slower than JS -> 1.7 to 2x faster) | done |
| M112 `===` and `!==` between dates (identity) | done |
| M113 `T | null | undefined` (`Nothing::Both`, `Option<Option<T>>`, `Kind::Undefined`) | done |
| M114 `x?: T | null` (property and parameter) | done |
| (test helper) a build that fails only because `wasm-opt` was not yet installed (parallel builds race) is tried once more | done |
| M231 export lists `export { a, b as c }`; `export const x: User` now gives the right error | done (not committed yet) |
| M230 default imports (`export default`, `import x from`) and namespace imports (`import * as m`) | done (not committed yet) |
| M229 `export const a = 5` exported to JavaScript as a live binding filled in after `init()` | done (not committed yet) |
| M228 destructuring at the top level (`const { a: v } = ...`, `const [x, y] = ...`) | done (not committed yet) |
| M227 `let a = null;` takes its type from a later assignment in the same scope | done (not committed yet) |
| M226 a function with no `return value` is `void`; its return type may be left out | done (not committed yet) |
| M225 statements at the top level, run in order when the program loads | done |
| M224 `Array.from(items, fn)` | done |
| M223 `Level[1]`: a written-out number that a member has names it (a `string`) | done |
| M222 `flat(depth)` | done |
| M221 a rest parameter after parameters with a default or optional | done |
| M220 `never` as a parameter type (`assertNever(x: never)`) | done |
| M219 `scrollTop`/`scrollLeft` assignment, `scrollIntoView()` | done |
| M218 `getBoundingClientRect` and `DOMRect` | done |
| M217 `offsetWidth`, `clientHeight`, `scrollTop` and the other layout reads | done |
| M216 `localStorage`, `sessionStorage` | done |
| M215 `insertAdjacentHTML` | done |
| M214 `children`, `childElementCount`, `firstElementChild`, `lastElementChild`, `nextElementSibling`, `previousElementSibling` | done |
| M213 `after`, `before`, `cloneNode` | done |
| M212 `window.setTimeout` and the other timers on `window` | done |
| M211 `disabled`, `hidden`, and the names of the other element types | done |
| M210 `document.body`, `append`, `prepend`, `replaceChildren` | done |
| M209 `innerHTML` read and write on elements | done |
| M208 a rest parameter in a generic function | done |
| M207 `switch` on a property or any value; a field `kind: "a" | "b"` in a plain interface | done |
| M206 `interface C extends B<number>` and `interface N<T> extends B<T>` (members copied) | done |
| M205 `readonly [a, b]` tuple types | done |
| M204 a `switch` naming every member of a number enum is exhaustive | done |
| M203 `Object.keys`/`Object.values` of a text enum | done |
| M202 an arrow passed to a generic function need not write its result type (`Checker::arrow_result`) | done |
| M201 `r[k]` is a value inside `for (const k in r)`; the loop skips keys deleted before their turn | done |
| M200 callbacks of array methods with no parameters (`a.map(() => 0)`, `Array.from({ length: n }, () => [])`) | done |
| M199 an inline object type that names a type parameter (`{ p: number; v: T }[]` in `class Q<T>`) | done |
| M198 `Object.freeze({ ... })` and `Object.freeze([ ... ])` (shallow) | done |
| M197 `{ ... } as const`: an object with `readonly` fields and literal texts | done |
| M196 `x ||= []` (a list, object or `new` on the right) as `??=`, also as a value; a template-literal key may be repeated | done |
| M195 `regexp.lastIndex = n` | done |
| M194 `a.keys()`, `a.values()`, `a.entries()` on arrays and `set.entries()` as values (lists) | done |
| M193 `RegExp` `source`, `flags`, `global` and the other flag properties, `lastIndex` (read only) | done |
| M192 `Set` `union`, `intersection`, `difference`, `symmetricDifference`, `isSubsetOf`, `isSupersetOf`, `isDisjointFrom` | done |
| M191 `SyntaxError`, `EvalError`, `URIError` (new, `instanceof`, `extends`); the URI functions throw a catchable `URIError` | done |
| M190 `encodeURIComponent`, `decodeURIComponent`, `encodeURI`, `decodeURI` (the host's own; a malformed text stops) | done |
| M189 `a.length = n` cuts an array short (`a.length = 0` empties it); a larger `n` stops | done |
| M188 `Object.entries(r)` as a value: a list of `[key, value]` tuples | done |
| M187 `Math.fround`/`clz32`/`imul`, `Number.MAX_VALUE`/`MIN_VALUE`, `Object.hasOwn(r, k)`, `r.hasOwnProperty(k)`, `s.concat(...)` | done |
| M186 `this` as the return type of a method (`add(x): this`, chained calls; a subclass that inherits one gets itself back) | done |
| M185 generic arrow functions in a top-level `const`: `const first = <T>(a: T[]): T => a[0]` (a function, not a closure; not exported) | done |
| M184 a `T \| null` or `T \| undefined` as text (`${x}`, `"a" + x`, `String(x)`) is "null" or "undefined", as in JS | done |
| M183 `includes`/`indexOf` on arrays of enum members; `[a, b] as const` with items of different types is a tuple (so `new Map(list.map(x => [k, x] as const))` works) | done |
| M182 `switch (true)` with a condition in each `case` | done |
| M181 `replace`/`replaceAll` with a function: `s.replace(/a/g, m => ...)` (the match only; no groups or position) | done |
| M180 an array as text: `a.toString()`, `String(a)`, `${a}`, `"x" + a` (= `join()`; nested arrays and objects as items are rejected) | done |
| M179 `Math.max(...a, 0)`: a spread among other arguments (narrowing by assignment was already done) | done |
| M178 object literals with no type written | done |
| M177 `Result`, `Box`, `Cell` ... may be declared: renamed in the generated Rust | done |
| M176 boolean tags: `{ ok: true } \| { ok: false }` | done |
| M175 `type`, `tag`, `status`, `variant` as the tag of an object union, not only `kind` | done |
| M174 type predicates `x is T` (`filter` gives `T[]` for `T \| null` items) | done |
| M173 `enum` inside a function | done |
| (leak) a local function that is only called holds itself weakly: no more cycle | done |
| M172 `Math.floor`, `Number.isInteger` as function values | done |
| M171 `with`, `toSpliced` | done |
| M170 `Array.of`, `void x;` as a statement | done |
| M169 local functions and self-recursive arrow functions | done |
| M168 intersection types `A & B` | done |
| M167 number literal types (`1 | 2 | 3`) as `number` | done |
| M166 patterns inside patterns (`const { p: { x } } = a`) | done |
| M165 computed keys `{ [key]: value }` in a `Record` literal | done |
| M164 `toSorted`, `toReversed` | done |
| M163 `never` as the return type of a function or a method | done |
| M162 a tuple spread into a call (`f(...pair)`) | done |
| M161 `Object.fromEntries(pairs)`, `new Map(pairs)` from a list | done |
| M160 defaults for type parameters (`<T = number>`) on classes, interfaces and types | done |
| M159 `substr`, `set.values()`/`set.keys()` | done |
| M158 `map.keys().next().value` (and `values()`) | done |
| M157 `??=` on `record[key]` and as a value (`(r[k] ??= []).push(x)`) | done |
| M156 `===` and `!==` between functions (identity) | done |
| M155 getters and setters in a base class, and as the properties of an interface | done |
| M154 a type parameter as the key of a `Map` or `Set` (`has_bad_key`, `Generics::bad_key`) | done |
| M153 `NaN`/`Infinity` as values, `map.entries()` and a map as pairs | done |
| M152 the array as the third parameter of a callback (`with_array`) | done |
| M151 `reduce`/`reduceRight` with no first value (`Array::reduce_first`) | done |
| M150 `n.toLocaleString(locale)` on the host (`NumberFn::ToLocale`, `rt-js` `number_locale`) | done |
| M149 `a.fill(value, start, end)` on any array, `Array.isArray` | done |
| M148 an object with `toString(): string` is text (`with_to_string`) | done |
| M147 `class C<T> implements I<T>` (`TypeDecl::implements_applied`, `Generics::apply_links`) | done |
| M146 `#private` names (`private_names.rs` rewrites the tree after parsing) | done |
| M145 an interface that is only an index signature is a `Record` (second probe of 42 snippets) | done |
| M144 `static get` and `static set` (`Static::getter`, `Static::setter`) | done |
| M143 `split(sep, limit)`, `toLocaleUpperCase`, `toLocaleLowerCase` | done |
| M142 `() => ++c` gives the value; `b = 2` needs no type (found by a probe of 42 snippets) | done |
| M141 an interface with only a call signature is a function type (`sole_call_signature`) | done |
| M140 `structuredClone(x)` through `JSON.stringify` and `JSON.parse` (`ConsoleMethod::Clone`) | done |
| M139 `static { ... }` blocks (`StaticStep`, a block among the initializer statements) | done |
| M138 `for ... in` over an array (indexes as text: `Method::IndexKeys`, `Array::index_keys`) | done |
| M137 comma operator as a statement and in a `for` update (`SequenceExpression` as a block of effects) | done |
| M136 labels: `outer: for`, `break outer`, `continue outer` (`label` on loops, `BreakTo`/`ContinueTo`) | done |
| M135 `keyof T` as a union of texts (`types/keys.rs`) | done |
| M134 `"a" in x` narrowing, unions of objects without `kind` (`union_in`, `in_facts`) | done |
| M133 `Object.assign({}, a, b)` as `{ ...a, ...b }` | done |
| M132 `s.codePointAt(i)` (`StringMethod::CodePointAt`) | done |
| M131 `new Array(n).fill(value)` (`NumberFn::Filled`, `Array::filled`) | done |
| M130 `toPrecision`, `toExponential` (`rt-core/src/number/exponent.rs`) | done |
| M129 `n.toString(radix)` (`NumberFn::ToRadix`, `rt-core/src/number/radix.rs`) | done |
| M128 `Partial`, `Required`, `Readonly`, `Pick`, `Omit` of interfaces (`types/derived.rs`) | done |
| M127 `value satisfies T` (`ExprKind::Satisfies`) | done |
| M126 `[...] as const`: a `readonly` list, deeply | done |
| M125 `[a, b] = [b, a]`: assigning to an array pattern (`statements/array_assignment.rs`) | done |
| M124 regex `exec` and `matchAll` (`StringMethod::Exec`/`MatchAll`, `exec_regexp`, `match_all_regexp`), and the types `RegExpExecArray`/`RegExpMatchArray` | done |
| M123 unary `+x`, the same as `Number(x)` | done |
| M122 `Number`, `String` and `Boolean` as function values (`.map(Number)`, `.filter(Boolean)`) | done |
| M121 `class E extends Error`: `message`, `name`, `super(message)`, `throw`, `instanceof` and narrowing in `catch` (`TypeDecl::error`, `ExprKind::ErrorFrom`, `Error::from_object`/`downcast`) | done |
| M120 `sort()` without a comparison, on numbers and strings (`Array::sort_by_text`) | done |
| M119 object types written inline (`{ x: number }`), made into interfaces by a walk of each file (`types/inline.rs`) | done |
| M118 `i++`, `--i`, `a = b` as values (`ExprKind::Effect`) | done |
| M117 two missing-runtime bugs: a program that only reads `Date.now()` lacked `__rt`, and `Array.from({ length }, fn)` alone lacked `Array` | done |
| M116 the loose `x == null` / `x != null` | done |
| M115 constraints on classes and interfaces (`class Shelf<T extends Named>`) | done |
| Benchmarks re-measured after M78 (2026-12-03): nothing moved beyond the spread of the machine; a build into an old `build/<name>/` now clears the runtime folders, which broke on files left by the refactor | done |
| M78 an error that nothing catches reaches the JS caller of an export as an exception of the same class and message | done |
| Next: the same for arrow functions (every callback type would carry a `Result`) and getters; a program with no `try` at all still stops | open |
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

Next candidates, by how much everyday TypeScript meets them: speed: string
allocations, arrays across the boundary, DOM-heavy code.

**Target stated by the author (2026-12-05):** compile a whole source tree (a vanilla JS
or TS project of many files), not one file. Not started; see `docs/BRIEF.md` (section 1 and
the decisions table) and `.claude/memory/project-source-target.md`.

`enum` is common too, but Node 26 runs no file with one (its type stripping
refuses it, and the flag that translated it is gone), so tests could only compare
with a build by `tsc`.

Also rejected today, from a check of common TypeScript: `async` (it belongs with the
server phase, which waits for the author).
(`for ... in` over a `Record` is done: M81; generics: M83 and M84, with the
limits listed in the README: constraints and generic methods; `new Box(1)` without its
types is M100.)

Smaller gains still open: strings still cost one allocation each; a function with
a changeable array parameter that it never changes could be treated as
`readonly`.

Ideas, roughly by how much a program is likely to want them:

- collections that hold `undefined`;
- keeping the hash of a string, for word counting, which is still 1.8x slower
  than JavaScript;
- errors that reach the JS caller of an export as exceptions;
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
| B1 | **Fixed 2026-12-02** (bit for bit on x64; on arm64 JS itself differs in about 1 call in 500, see BRIEF). `sin`, `cos`, `log`, `log10` and similar differed from V8 in the last digit | Rust's math library is not V8's | ported into `rt-core/src/v8_math/`; 7,902 calls match Node bit for bit |
| B2 | **Fixed 2026-12-02.** `toUpperCase`/`toLowerCase` differed from Node for 41 characters | Rust's Unicode is newer; Chrome 158 agrees with Node on all 41 (checked), not with Rust | those letters are left unchanged (`string_case_exceptions.rs`); 0 differences over every code point |
| B3 | **Fixed 2026-12-02 (no silent stop).** An ordinary stop a few frames short of the engine's call limit lost its report, and the next call could stop silently too (34 and 31 of 61 pairs at 150 and 300 KB) | the hook is cut off while it works, and the standard library then keeps the instance marked as "in a panic hook" | the hook keeps the line and the report before it shows them; the next call shows what was kept; a call that finds the instance marked as busy (`std::thread::panicking()`) shows the report and is refused, and the one after gets the fresh instance. 0 of 61 silent at 150, 300 and 984 KB. Left: a call cut off before its stop began is only the engine's `RangeError`, and a page program's listeners keep their own report |
| B4 | **Fixed 2026-12-02.** A top-level `let` could not be narrowed by a check | a function may change it between the check and the use | narrowed now until a call that runs the program's code, a `new`, a loop turn or a closure; 21 calls match JS; a getter or setter that changes a `let` is not seen |
| B5 | **Measured and made visible 2026-12-02; the restart itself stays.** After a stop the top-level variables start again, where JS would keep them (a program with `counter`, `label` and `history` went from `bumped 203 / 203 / 3` in JS to `bumped 1 / 1 / 1` in Wasm) | A stop is a Wasm trap, with no unwinding: leaked memory, a `RefCell` possibly still borrowed and a stack pointer left deep make the old instance untrustworthy | The report of a program without a page now ends with `(the top-level variables start again from their first values)`. Keeping some variables across the stop was rejected: it leaves a state that neither JS nor a fresh start has |
| B6 | **Fixed 2026-12-02 (3 steps), with limits.** Objects that refer to each other in a cycle are collected between calls: the runtime collector (`rt-core`), registration of the types that can refer to themselves, a collection when any call ends (also a listener or a timer in a page), also through `Map`, `Set` and `Record`. Memory after a warm-up call grew 0.0 MB over 3,100 calls in Node and over 40 clicks in Chrome (before: about 25 MB per 1,000 trees). Still kept: a cycle through a function value or a never-`null` field. Cost: `buildTrees` +10%, `walkList` +40% | `Rc` counts never reach 0 in a cycle | a cycle through a closure: use `WeakRef` (built, see the README) |
| B7 | **Fixed 2026-12-02 for what a listener captures directly.** A listener that held its row, another element of the row, or an input that reads its own value kept the whole part of the page alive after removal (30,000 DOM nodes per 10,000 removed rows, still so after B6) | Rust's handle to an element is a strong root for JavaScript, and the element holds the listener that holds the handle: a cycle that neither collector sees | an inline listener holds its elements weakly (`WeakRef`) and the element it is on holds them (`keep`), so JavaScript sees one graph; 0 nodes kept in all 5 shapes. Not covered by that: elements reached through `this`, an object, a variable holding the listener, or a timer; those take a `WeakRef<HTMLElement>` |

Not bugs, but in the same list: the language gaps and speed gaps below. (`Record` is
complete since M69: number and fixed keys, `in`, `delete`, `Object.entries` in a loop,
printing.)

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
- An error just short of the engine's limit on nested calls is reported by the next call
  if it was cut off, and that call may be refused once (see
  [stops](../README.md#running-out-of-stack-or-memory)).
- After a stop the top-level variables start again (the report says so).
- `console` shows properties in declaration order and functions without names,
  and `console.trace` shows Wasm frames, not source lines.
- `**` with an exponent other than 2 or 0.5 calls JavaScript.
- The page support is partial: no `children`; only keyboard and `submit`
  listeners receive an event, and a click listener cannot ask what was clicked.
- A listener that holds an element **through** `this`, an object, a variable that holds
  the listener, or a timer still keeps that element alive, also after removal (see
  the README, "Elements that a listener holds").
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
