---
name: history
description: "The user's requests and choices on tsrs in order, for context that git history does not show"
metadata:
  node_type: memory
  type: project
  originSessionId: ca0ac9f4-e4f4-46c3-8be8-e4d819d15f78
  modified: 2026-12-01T04:14:08.298Z
---

Work began on 2026-11-29 from a project brief the user pasted (now
`docs/BRIEF.md`). One line per request that shaped the work:

- Asked for `number` and `i32` to be explained: `i32` is an addition to
  TypeScript's types, kept as a type alias so `tsc` accepts the files.
- Gave the remote repository and the rule in [[commits-no-ai-author-no-email]].
- Asked for notes so the work can move to another device.
- Asked (in Vietnamese) to split large files into short ones, one job each.
- Chose to add everyday language features: `console.log` and all other `console`
  methods, `Math`, `? :`, string and array methods.
- Asked about performance several times; wants plain comparisons with JavaScript.
- 2026-12-01: asked for [[autonomous-milestones]].
- 2026-12-01: optional properties, chose option A ("pl A"): `T | undefined` is a
  type of its own, kept apart from `T | null` (M38).
- 2026-12-01: approved M39, `undefined` straight from lookups and `?.`.
- 2026-12-01: asked for these notes to live in `.claude` inside the repository,
  with no path that is right on one machine only, set up by a command rather than
  a helper script.
- 2026-12-01: for M40, chose that the kind of empty a type does not name stops
  the program.
- 2026-12-01: stated the targets: (1) compile JS/TS to Rust and Wasm so that it
  runs faster in the browser; (2) a tool like Node.js that runs on the server, in
  Rust. Stating them did not start the server phase.

- 2026-12-01: approved M41 (`import` between files) with all three
  recommendations: paths with or without `.ts`, an error for a type imported
  without `import type`, and an error, for now, when two files declare the same
  name.

- 2026-12-01: did not follow what M42 meant from its short description; after an
  example with the same name in two files, approved it. Explain a next step with
  an example when proposing it.

- 2026-12-01: for arrays across the export boundary, said to base it on how
  JavaScript and TypeScript basically handle them, and approved (M43): changes are
  copied back, and the program stops where a copy cannot behave like JavaScript.
- 2026-12-01: during M43, "remember that should support ts also".

- 2026-12-01: asked whether the slow tests could run on many threads; several
  builds now run at once.
- 2026-12-01: asked for another idea than copying arrays, and chose "B first for
  now" (M44: make the copying and top-level variables faster) before "C" (shared
  memory with `Float64Array`).

- 2026-12-01: after the measurements of `Float64Array` and shared memory, said to
  keep arrays as they are now and move to other things.

- 2026-12-01: chose A, variables without a type (M45), and in it option 2: a
  whole number makes a `number`, never `i32`.

- 2026-12-01: back on the Mac, said "continue"; M46, faster loop counters.
- 2026-12-01: said "continue" to M47, `export const` functions (their "B"), and
  again to M48, `readonly` arrays, to M49, destructured parameters, to M50, `static` members, to M51, getters and setters, and to M52, `switch` on a number.

- 2026-12-02: asked for milestones to follow each other without approval, with the
  design choices left to the assistant, toward phase 1 (see
  [[autonomous-milestones]]).

**Why:** a new machine has none of the earlier conversations.

**How to apply:** add a line when the user makes a choice that the code and the
decisions table would not explain. See [[handover]].
- 2026-12-02: after M67, said to note it and stop there: the autonomous run is paused until they say continue.
- 2026-12-02: said "yes try it" to M68 (`Record`, `Object.keys`), then asked for TDD from now on: failing test first, then the code.
- 2026-12-02: asked for "enum then try" (M70 enums, M71 `try`/`catch`), then to note it and stop after M71.
- 2026-12-03: said "ok" for M87 to M89 (class `extends`, `JSON.stringify`, `JSON.parse`), then "okay, continue" for M90 (regular expressions) and M91 (`Date`), then to note it and stop.
- 2026-12-03: said "continue" after the pause; M92 (exported enums).
- 2026-12-03: said "ok do it" for M93 (`abstract` classes).
- 2026-12-03: said "ok" for M94 (`instanceof` on interfaces and base classes).
- 2026-12-03: said "ok" for M95 (`Date` setters).
- 2026-12-03: said "ok" for M96 (`new Date(y, m, d, ...)`).
- 2026-12-03: said "ok" for M97 (`Date.UTC`, `Date.parse`).
- 2026-12-03: said "ok" for M98 (abstract properties).
- 2026-12-03: said "ok" for M99 (`JSON.parse` of unions).
- 2026-12-03: said "ok" for M100 (`new Box(1)` with inferred types).
- 2026-12-03: said "ok" for M101 (generic methods).
- 2026-12-03: said "ok" for M102 (explicit type arguments at method calls).
- 2026-12-03: said "oka" for M103 (constraints on generic functions and methods).
- 2026-12-03: said "ok" for M104 (generic type aliases).
- 2026-12-03: said "ok" for M105 (unions with generic members).
- 2026-12-03: said "ok" for M106 (errors in arrows and getters; found getters done).
- 2026-12-03: said "ok" for M107 (`JSON.parse` of tuples, enums and text unions).
- 2026-12-03: said "okay" for M108 (Date text and comparison; `T | null | undefined` put aside).
- 2026-12-03: said "ok do it" for M109 (printing a Date).
- 2026-12-03: said "ok" for M110 (speed: array reads).
- 2026-12-03: said "ok" for M111 (speed of closures: measured, nothing changed).
- 2026-12-03: said "okay" for M112 (`===` between dates).
- 2026-12-03: said "ok" to the plan for `T | null | undefined` (M113).
- 2026-12-03: said "try" for M114 (`x?: T | null`).
- 2026-12-03: said "ok" for M115 (constraints on classes and interfaces).
- 2026-12-03: after M115, said "note it": the autonomous run is paused until they say continue.
- 2026-12-03: after the pause at M115, asked what to do, then said "continue": M116 (the loose `x == null`).
- 2026-12-03: said "ok" after M116: M117 (two bugs found by a probe of common snippets) and M118 (`i++` as a value).
- 2026-12-03: said "yes" to M119 (object types written inline).
- 2026-12-03: said "ok" after M119: M120 (`sort()` without a comparison).
- 2026-12-03: said "ok" after M120: M121 (`class E extends Error`).
- 2026-12-03: said "okay" after M121: M122 (`Number` as a function value).
- 2026-12-03: after M122 the run went on: M123 (unary `+x`).
- 2026-12-03: the run went on: M124 (regex `exec` and `matchAll`).
- 2026-12-03: the run went on: M125 (`[a, b] = [b, a]`).
- 2026-12-03: the run went on: M126 (`as const` on lists).
- 2026-12-03: the run went on: M127 (`satisfies`).
- 2026-12-03: the run went on: M128 (`Partial`, `Pick`, `Omit` and the like).
- 2026-12-03: the run went on: M129 (`toString(radix)`).
- 2026-12-03: after M129, said to note it and stop: the autonomous run is paused until they say continue.
- 2026-12-04: said "ok" after the pause: M130 (`toPrecision`, `toExponential`).
- 2026-12-04: said "ok": M131 (`new Array(n).fill(value)`).
- 2026-12-04: said "ok": M132 (`codePointAt`).
- 2026-12-04: said "ok": M133 (`Object.assign({}, a, b)`).
- 2026-12-04: after M133, said "note it": the autonomous run is paused until they say continue.
- 2026-12-04: after "read source code" (an overview of the code, no change), said "ok": M134 (`"a" in x`).
- 2026-12-04: said "ok": M135 (`keyof`).
- 2026-12-04: said "ok": M136 (labels).
- 2026-12-04: said "ok": M137 (comma operator).
- 2026-12-04: said "ok": M138 (`for ... in` over arrays).
- 2026-12-04: said "ok": M139 (static blocks).
- 2026-12-04: said "ok": M140 (`structuredClone`).
- 2026-12-04: said "ok": M141 (call signatures in interfaces).
- 2026-12-04: said "ok": M142 (a probe of everyday snippets; `() => ++c`, `b = 2`).
- 2026-12-04: said "ok": M143 (`split` limit, locale case methods).
- 2026-12-04: said "ok": M144 (static getters and setters).
- 2026-12-04: said "ok": M145 (index signatures; a second probe).
- 2026-12-04: said "ok": M146 (`#private` names).
- 2026-12-04: said "ok": M147 (generic interfaces implemented by classes).
- 2026-12-04: said "ok": M148 (`toString()` as text).
- 2026-12-04: said "ok": M149 (`fill` with a range, `Array.isArray`).
- 2026-12-04: said "ok": M150 (`toLocaleString` on numbers).
- 2026-12-04: said "ok": a third probe; M151 (`reduce` without a first value); object rest left out on purpose.
- 2026-12-04: said "ok": M152 (`(x, i, arr)` callbacks).
- 2026-12-04: said "ok": M153 (`NaN`, `Infinity`, `map.entries()`).
- 2026-12-05: said "ok": larger realistic programs tried; M154 (generic `Map` keys).
- 2026-12-05: said "ok": M155 (accessors in base classes and interfaces).
- 2026-12-05: said "ok": M156 (comparing functions).
- 2026-12-05: said "ok": M157 (`??=` on a slot and as a value).
- 2026-12-05: said "ok": M158 (`map.keys().next().value`).
- 2026-12-05: after M158, said "note it": the autonomous run is paused until they say continue.
- 2026-12-05: said "continue" after the pause: a fifth probe; M159 (`substr`, set views).
- 2026-12-05: said "ok": M160 (generic defaults).
- 2026-12-05: said "ok": M161 (`Object.fromEntries`, `new Map(pairs)`).
- 2026-12-05: said "ok": M162 (a tuple spread into a call).
- 2026-12-05: said "ok": M163 (`never`).
- 2026-12-05: said "ok": a sixth probe; M164 (`toSorted`, `toReversed`).
- 2026-12-05: said "ok": M165 (computed keys in a Record literal).
- 2026-12-05: said "ok": M166 (nested destructuring).
- 2026-12-05: said "ok": M167 (number literal types).
- 2026-12-05: said "ok": M168 (intersection types).
- 2026-12-05: said "ok": M169 (local functions that may call themselves).
- 2026-12-05: said "ok": a seventh probe; M170 (`Array.of`, `void x;`).
- 2026-12-05: said "ok": M171 (`with`, `toSpliced`).
- 2026-12-05: said "ok": M172 (`Math`/`Number` functions as values).
- 2026-12-05: said "ok": the leak of local functions (weak self-reference).
- 2026-12-05: said "ok": M173 (local `enum`).
- 2026-12-05: said "ok": an eighth probe; M174 (type predicates).
- 2026-12-05: said "ok": M175 (other names for the tag of a union).
- 2026-12-05: said "ok": M176 (boolean tags).
- 2026-12-05: said "ok": M177 (names that only Rust uses).
- 2026-12-05: said "ok": M178 (object literals with no type).
- 2026-12-05: said "ok": M179 (`Math.max(...a, 0)`).
- 2026-12-05: said "ok": M180 (an array as text).
- 2026-12-05: said "ok": a ninth probe; M181 (regex replace with a function).
- 2026-12-05: said "ok": M182 (`switch (true)`).
- 2026-12-05: said "ok": realistic programs; M183 (enum `includes`, `as const` tuples).
- 2026-12-05: said "ok": a default using an earlier parameter declined; M184 (nullable values as text).
- 2026-12-05: said "ok": M185 (generic arrow functions).
- 2026-12-05: said "ok": `unknown` declined; M186 (`this` return type).
- 2026-12-05: said "ok": a survey of 205 built-in calls; M187 (`fround`, `clz32`, `imul`, `MAX_VALUE`, `hasOwn`, `concat`).
- 2026-12-05: said "ok": M188 (`Object.entries` as a value).
- 2026-12-05: said "ok": M189 (`a.length = n`).
- 2026-12-05: said "ok": M190 (URI functions).
- 2026-12-05: said "ok": M191 (more error classes, catchable `URIError`).
- 2026-12-05: said "ok": M192 (`Set` algebra).
- 2026-12-05: said "ok": M193 (`RegExp` properties).
- 2026-12-05: said "ok": M194 (array `keys`/`values`/`entries` as values).
- 2026-12-05: said "ok": M195 (`lastIndex` write).
- 2026-12-05: said "ok": a tenth probe; M196 (`||=` with a list on the right).
- 2026-12-05: said "ok": M197 (`as const` on objects).
- 2026-12-05: said "ok": M198 (`Object.freeze`).
- 2026-12-05: said "ok": an eleventh probe; M199 (inline object types in generic classes).
- 2026-12-05: said "ok": M200 (callbacks with no parameters).
- 2026-12-05: said "ok": M201 (`r[k]` in a `for ... in` loop).
- 2026-12-05: said "ok": M202 (arrows with no result type passed to generic functions).
- 2026-12-05: said "ok": M203 (`Object.keys`/`values` of an enum).
- 2026-12-05: said "ok": a twelfth probe; M204 (exhaustive `switch` on a number enum).
- 2026-12-05: said "ok": M205 (`readonly` tuples).
- 2026-12-05: said "ok": M206 (interface `extends` a generic interface).
- 2026-12-05: said "ok": a thirteenth probe of realistic programs; M207 (`switch` on a property or any value).
- 2026-12-05: said "ok": M208 (rest parameter in a generic function).
- 2026-12-05: said "ok": a fourteenth probe of realistic programs; M209 (`innerHTML`).
- 2026-12-05: said "ok": a fifteenth probe of DOM programs; M210 (`document.body`, `append`, `prepend`, `replaceChildren`).
- 2026-12-05: said "ok": M211 (`disabled`, `hidden`, more element type names).
- 2026-12-05: said "ok": M212 (timers on `window`).
- 2026-12-05: said "continue work on missing you mention" (the DOM items): M213 (`after`, `before`, `cloneNode`).
- 2026-12-05: the DOM work went on: M214 (element navigation).
- 2026-12-05: the DOM work went on: M215 (`insertAdjacentHTML`).
- 2026-12-05: said "ok": M216 (`localStorage`, `sessionStorage`).
- 2026-12-05: said "ok": M217 (layout reads).
- 2026-12-05: said "ok": M218 (`getBoundingClientRect`).
- 2026-12-05: said "ok": M219 (scroll writes, `scrollIntoView`).
- 2026-12-05: said "ok": a sixteenth probe; M220 (`never` parameters).
- 2026-12-05: said "ok": M221 (rest parameter after a default).
- 2026-12-05: said "ok": M222 (`flat(depth)`).
- 2026-12-05: said "ok": M223 (`Level[1]` as a `string`).
- 2026-12-05: said "ok": a seventeenth probe of realistic programs; M224 (`Array.from(items, fn)`).
- 2026-12-05: after M224, said "note it": the autonomous run is paused until they say continue.
- 2026-12-05: while paused, asked to note the target: compile a whole source tree (vanilla JS or TS), not one file ([[project-source-target]]).
- 2026-12-05: while paused, asked for the basic `const x = 5; console.log(x);` to work: M225 (statements at the top level).
- 2026-12-05: asked for `build --watch`, then pasted snippets to make work (`let a = null`, unions of assigned kinds, a function with no return type, top-level destructuring, `export const a = 5`): M226 to M229, each "base on js/ts".
- 2026-12-05: said "please don't auto commit at currently until I ask": see [[feedback-no-auto-commit]].
- 2026-12-05: asked what is still missing; then "note it": the run is paused, nothing from M225 on is committed except M225 itself.

- 2026-12-05: committed M226 to M229 on request ("commit push"); asked what next, said "ok" to the plan: default and namespace imports (M230), then `tsrs check`.
