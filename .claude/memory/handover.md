---
name: handover
description: "Where the work stands, what to do next and the open questions"
metadata:
  type: project
---

State on 2026-12-02: milestones M1 to M71 are done (M71 is `try`/`catch`). All checks were clean after
M71 on Linux (WSL).

**Resumed** (2026-12-02): the author paused after M67, then said "yes try it" for M68 (`Record`, `Object.keys`, `Object.values`) and asked for **TDD**: write the failing test first, see it fail for the right reason, then implement. Keep going one milestone at a time with [[autonomous-milestones]] unless they stop again.

**Recommended next:** the candidates in `docs/STATUS.md`, starting with what
everyday TypeScript meets first.

**Why this one:** the goal is phase 1, TypeScript running in the browser as Wasm.

**How to apply:** do not wait for approval; follow [[autonomous-milestones]].

Questions that were waiting for the user, now to be decided and recorded (see
[[autonomous-milestones]]), except the server phase:

- Objects across the export boundary: arrays cross since M43, as copies written
  back. Objects would need more, since they can refer to each other.
- Whether `null` for a plain parameter with a default value (`a: number = 5`)
  should stop, as it does for the types of M40. Today it gets the default.
- `try`/`catch`: changes how all generated code looks. Recommended to wait.
- `async` and `fetch`: need a design of their own.
- The native and server phase: only when the user asks for it.

Other candidates, and the known limits, are in `docs/STATUS.md`. Decisions made
so far are in the table in `docs/BRIEF.md`.

**Open bugs** (2026-12-02): B1 to B7 are listed in `docs/STATUS.md`, section
"Open bugs". The author wants each resolved in turn, test first. Start with the
one they name; otherwise B1 (math), then B7 and B6 (leaks). Update the table when
one is fixed.

**Paused** (2026-12-02): after M71 (`try`/`catch`, pushed as 6c896cf) the author said to note it and stop. The autonomous run is paused until they say continue. Next when resumed: enum E3 (export/import of enums), then errors reaching a JS caller as exceptions, `finally`.

**Update** (2026-12-02, Mac): after the refactor and the four e2e fixes, a larger scratch program (a task list and a calculator parser) was used to find gaps; fixed: untyped fields with plain values, `union as Member`, text narrowing, `record[k] += v`, `list[i]` as `undefined`. Done after that: M73 (a `throw` in a method reaches the caller's `try`) and M74 (parameter properties). Still open: the same for constructors, arrows, getters; `new Map([...])` with entries is rejected.

**Update** (2026-12-03): M78 (errors reach a JS caller) and M79 (a pool allocator, `rt-core/src/pool.rs`, the first `unsafe` in the runtime; see the decisions table for numbers and the one loss, `buildTrees`) are done. Open: errors thrown in arrow functions and getters still stop; `buildTrees` could be won back with a chunk-returning slab allocator; `walkList` is still 4x slower than JS (registry `Weak` per object is about 20% of it).

**Update** (2026-12-03): M80 (cycle registry places, `Slot`): `buildTrees` is back to JS parity (45 ms) and `walkList` is 102 ms against 28 in JS. Still open: `walkList` (registry push/pop per object is the rest of the gap), errors in arrow functions and getters.

**Update** (2026-12-03): M81 (`for ... in` over a `Record`) done. Still rejected, by how often everyday TS meets them: generics, `extends`/`implements` and methods in interfaces, tuples, `JSON`, regular expressions, `async`, `Date`. Plan: tuples (M82), then generics, then interfaces with methods.

**Update** (2026-12-03): M82 (tuples) done. Next in the plan: generics, then `extends`/`implements` with methods in interfaces (Rust traits; explain them to the author first), `JSON`, regular expressions, `async`.

**Update** (2026-12-03): M83 (generic functions, by copying: `ast::instance`, `checker/expressions/generics.rs`) done. Next: M84 generic classes and interfaces (`Stack<T>`, `Box<T>`: instantiate a type declaration per set of types, in the frontend where annotations are resolved; `value_type` is `&self`, so the table of types needs interior mutability or a pre-pass that finds every `Name<Args>`), then `extends`/`implements` (Rust traits), `JSON`, regular expressions, `async`.

**Update** (2026-12-03): M84 (generic classes and interfaces: `ast::Generics`, `ast::Retype`, `Type::Applied`) done. Next in the plan: `extends`/`implements` with methods in interfaces (Rust traits; explain them to the author first), then `JSON`, regular expressions, `async`. Open: `new Box(1)` without the types written, generic methods, constraints.

**Update** (2026-12-03): M85 (`implements`: interfaces with methods as Rust traits, `Rc<dyn Trait>`, `Upcast`, `objects/implements.rs`, `codegen/objects/traits.rs`) done. Next: interface `extends` (supertraits; a child interface value must also be its parents), then class `extends` (inheritance), `JSON`, regular expressions, `async`. Open: writes through an interface, optional properties, `instanceof` on interfaces, generic interfaces, errors through interfaces.

**Update** (2026-12-03): M86 (interface `extends`: `lower/inherit.rs`, supertraits, hidden literal structs, setters) done. Next: class `extends` (inheritance: `super`, overriding, `protected`; a base class that others extend would be a trait like an interface), then `JSON`, regular expressions, `async`.

**Update** (2026-12-03): M87 (class `extends`: copies into the subclass, a base class is also an interface `A` with the class `__A` behind it; `types/subclass.rs`, `types/heritage.rs`, `ast/rewrite.rs`) done. Next: `JSON`, regular expressions, `async`; open: `abstract`, generic bases, getters in a base, `instanceof` on interfaces/bases.

**Update** (2026-12-03): M88 (`JSON.stringify` through the console copier: `ConsoleMethod::Stringify`, `frontend/expressions/json.rs`, `rt-console` `stringify`) done; also fixed console impls for trait interfaces. Next: `JSON.parse` (typed by the expected type, with errors), regular expressions, `async`.

**Update** (2026-12-03): M89 (`JSON.parse` typed by the wanted type, checked at run time: `checker/expressions/json_parse.rs`, `codegen/console/json.rs`, `rt-console/json.rs`, a thrower with `SyntaxError`/`TypeError`) done. Next: regular expressions, `async`; open: `JSON.parse` of unions/tuples/enums, `instanceof` on interfaces, `abstract`.

**Update** (2026-12-03): M90 (regular expressions on the host `RegExp`: `rt-js/regexp.rs`, `checker/expressions/regexp.rs`, `frontend/expressions/regexp.rs`) done. Next: `async`; open: `exec`, `matchAll`, `lastIndex`, replacement functions, catching a bad pattern.

**Update** (2026-12-03): M91 (`Date` on the host, `rt-js/date.rs`, `checker/expressions/dates.rs`) done. `finally` was already done (stale note above). `async` is NOT started: CLAUDE.md lists it with the server phase. Next candidates: exported enums, `abstract`, `instanceof` on interfaces, `Date` setters, `JSON.parse` of unions.

**Paused** (2026-12-03): after M91 (`Date`, pushed) the author said to note it and stop. The autonomous run is paused until they say continue. Next when resumed: exported enums, then `abstract`, `instanceof` on interfaces, `Date` setters, `JSON.parse` of unions. `async` stays off until they ask (server phase).

**Update** (2026-12-03, Linux/WSL, Node 24.14): the author said "continue". M92 (`export enum` between files, `import type` for the type only; the file being built still cannot export one) done, and a text-enum variable used twice in one expression is now cloned, as a `string` is. `sort_nan_matches_js` fails here also on the unmodified M91 commit (V8's sort of an inconsistent comparator differs on Node 24; the notes were made on Node 26): not a tsrs change, check on Node 26. Next: `abstract`, `instanceof` on interfaces, `Date` setters, `JSON.parse` of unions.

**Update** (2026-12-03): the author said "ok do it"; M93 (`abstract` classes and methods: `types/abstract_members.rs`; the class `__A` is not written out, only its interface) done. Open: abstract properties, getters and setters. Next: `instanceof` on interfaces, `Date` setters, `JSON.parse` of unions.

**Update** (2026-12-03): the author said "ok"; M94 (`instanceof` with the classes of the program, on interfaces and base classes: `Kind::Instance`, `ExprKind::IsInstance`/`Downcast`, `objects/casts.rs`) done. Open: `instanceof` on a union of classes, on a `kind` union, or with a generic class. Next: `Date` setters, `JSON.parse` of unions, abstract properties.

**Update** (2026-12-03): the author said "ok"; M95 (`Date` setters: `DateSet`, `rt-js` `Date::set`) done. `browser::serve_rebuilds_and_reloads_the_page` failed once in a full run (562 s, busy machine) and passed alone: the known flake. Next: `new Date(y, m, d)`, `JSON.parse` of unions, abstract properties.

**Update** (2026-12-03): the author said "ok"; M96 (`new Date(year, month, ...)`: `NewDateParts`, `Date::from_parts`) done. Next: `Date.UTC`/`Date.parse`, `JSON.parse` of unions, abstract properties.

**Update** (2026-12-03): the author said "ok"; M97 (`Date.UTC`, `Date.parse`: `DateStatic`) done; `Date` is now complete except `toString`/locale formats, printing and `<` on dates. Next: `JSON.parse` of unions, abstract properties.

**Update** (2026-12-03): the author said "ok"; M98 (abstract properties: `AbstractField`, `types/abstract_members.rs`) done. Open: abstract getters and setters, a getter satisfying an abstract property. Next: `JSON.parse` of unions, then re-check `docs/STATUS.md` "Next candidates".

**Update** (2026-12-03): the author said "ok"; M99 (`JSON.parse` of unions: `json_union` in `codegen/console/json.rs`, `kind_index` in `rt-console`) done. Open for `JSON.parse`: unions of texts, enums, tuples. The rest of the list in `docs/STATUS.md` needs design choices (generic constraints and methods, `T | null | undefined`, `Date` printing, `async`).

**Update** (2026-12-03): the author said "ok"; M100 (`new Box(1)` without the types: `checker/expressions/generic_new.rs`, `Generics::declaration`) done. Open generics: methods with their own type parameters, constraints (`T extends X`), defaults, `type Maybe<T> = T | null`. Next: generic methods is the one everyday TS meets most.

**Update** (2026-12-03): the author said "ok"; M101 (generic methods: `checker/objects/generic_methods.rs`, `TypeInfo::generic_methods`) done. Open generics: explicit `b.map<string>(...)`, constraints (`T extends X`), defaults, `type Maybe<T> = T | null`, generic methods in extended or abstract classes.

**Update** (2026-12-03): the author said "ok"; M102 (types written at a method call, `b.map<string>(...)`: `ExprKind::GenericMethodCall`, `explicit_types`) done. Open generics: constraints (`T extends X`), defaults, `type Maybe<T> = T | null`, generic methods in extended or abstract classes, inferring from the wanted type alone.

**Update** (2026-12-03): the author said "oka"; M103 (`T extends X` on generic functions and methods: `Function::bounds`, `checker/expressions/bounds.rs`) done. Open generics: constraints on classes and interfaces, a constraint naming another parameter, defaults, `type Maybe<T> = T | null`, generic methods in extended or abstract classes.

**Update** (2026-12-03): the author said "ok"; M104 (generic `type` aliases: `Lowerer::generic_aliases`, expanded in `types/annotations.rs`) done. Open generics: constraints on classes, interfaces and aliases, defaults, unions of generic objects (`Ok<T> | Err`), generic methods in extended or abstract classes.

**Update** (2026-12-03): the author said "ok"; M105 (unions of objects with generic members, `type Result<T> = Ok<T> | Err`: `Generics::normalize`, `unify` arm for `Union` against `Tagged`) done. Open generics: constraints on classes, interfaces and aliases, defaults, a generic member in a union with a non-object, generic methods in extended or abstract classes.

**Update** (2026-12-03): the author said "ok"; M106 turned out smaller: getters and setters already pass errors to `try` (M73 covers them); added `tests/run/accessor_throws.ts` and fixed the README. Arrow functions still stop (a `Result` would have to travel through every callback; BRIEF M106 row). Next: `JSON.parse` of enums, tuples and texts such as `"a" | "b"`.

**Update** (2026-12-03): the author said "ok"; M107 (`JSON.parse` of tuples, enums and text unions: `codegen/console/json_checks.rs`, `rt-console` `check_*`, a `wasm_only` part in `tests/run/compare.mjs`) done. `JSON.parse` now makes everything but classes, `Map`/`Set` and `T | undefined`. Next: see `docs/STATUS.md` "Next candidates" (speed, `T | null | undefined`, `Date` printing); arrows that throw stay as they are.

**Update** (2026-12-03): the author said "okay"; M108 done, but not what was planned: `T | null | undefined` was looked at and put aside (it needs a second `Option` layer and `Kind::Undefined`, about 150 places; merging null and undefined would be wrong for `=== undefined`; see the BRIEF row). Did `Date` text (`toString`, `toLocale...String`, `${date}`) and `<` between dates instead. Open: printing a `Date`, `T | null | undefined`, speed (strings, hash).

**Update** (2026-12-03): the author said "ok do it"; M109 (printing a `Date`: `impl Log for __js::Date` written in `console/impls.rs` when `uses_date`, `JSON.stringify` via the host's `toJSON`) done. Open: `===` between dates, `Date.toJSON`, `T | null | undefined` (put aside, see BRIEF M108), speed (strings, hash), arrows that throw.

**Update** (2026-12-03): the author said "ok"; M110 (speed, array reads without a reader count: `Array::glance` in `rt-core/src/array/mod.rs`, BRIEF row has the measurements) done: `multiplyMatrices` is now faster than JS. Still slower than JS: `manyClosures` (3x), `walkList` and `buildTrees` (about 2x), `sumMixed`, `countWords`. Open: `T | null | undefined`, arrows that throw, `===` between dates.

**Update** (2026-12-03): the author said "ok"; M111 was a measurement only (`manyClosures`: the closure's allocation is the cost, no cheap fix; BRIEF row). The slower-than-JS rows left (`manyClosures`, `walkList`, `buildTrees`, `sumMixed`, `countWords`) are all allocation costs. Timings on this WSL machine vary by 30% between runs: alternate variants and take several runs.

**Update** (2026-12-03): the author said "okay"; M112 (`===` between dates) done; `Date` is as complete as planned (not: `toJSON`, locale options). Open: `T | null | undefined`, arrows that throw, constraints on classes and interfaces, `async` (off until asked).

**Update** (2026-12-03): the author said "ok" to `docs/PLAN-null-and-undefined.md`; M113 (`T | null | undefined`: `Nothing::Both`, `Option<Option<T>>`, `Kind::Undefined`, `collapse`, `IsNullValue`) done. Open: `x?: T | null`, loose `x == null`, a `Both` parameter with a default, arrows that throw, constraints on classes and interfaces, `async` (off until asked).

**Update** (2026-12-03): the author said "try"; M114 (`x?: T | null`) done, a one-line frontend change. Open: loose `x == null`, a `Both` parameter with a default, arrows that throw, constraints on classes and interfaces, `async` (off until asked).

**Update** (2026-12-03): the author said "ok"; M115 (constraints on classes and interfaces: `TypeDecl::bounds`, `Checker::bounds_hold`) done. Open: loose `x == null`, a `Both` parameter with a default, arrows that throw, `U extends T`, constraints on aliases, `async` (off until asked).

**Paused** (2026-12-03): after M115 (constraints on classes and interfaces, pushed as f621491) the author said "note it": the autonomous run is paused until they say continue. Next when resumed: arrows that throw (reach the caller's `try`), then loose `x == null`, a `Both` parameter with a default, `U extends T`, constraints on aliases. `async` stays off until they ask.

**Update** (2026-12-03): the author said "continue"; M116 (the loose `x == null` / `!= null`: `frontend/expressions/operator_kinds.rs` `loose_equality`) done. `async` stays off (server phase). Next: see `docs/STATUS.md` "Next candidates" (speed, collections holding `undefined`).

**Update** (2026-12-03): M117 (two missing-runtime bugs) done. A probe of ~70 small snippets found these gaps, in the order to do them: `x++` inside an expression (M118), an object type written inline `{ x: number }` (M119), `sort()` without a comparator, `class E extends Error`, `Number` as a value, `+s`, `exec`/`matchAll`, labels, comma operator, `keyof`/`Partial`/`satisfies`, `as const` arrays, array destructuring assignment `[a, b] = [b, a]`.

**Update** (2026-12-03): M118 (`i++`/`x = y` as values: `ExprKind::Effect`, `frontend/expressions/effects.rs`, `checker/expressions/effects.rs`, `codegen/expressions/effects.rs`) done. Next from the probe list: an object type written inline `{ x: number }`, `sort()` without a comparator, `class E extends Error`, `Number` as a value, `+s`, `exec`/`matchAll`, labels, comma operator, `keyof`/`Partial`/`satisfies`, `as const` arrays, `[a, b] = [b, a]`.

**Update** (2026-12-03): M119 (object types written inline: `frontend/src/types/inline.rs`, dependency `oxc_ast_visit`) done. Next from the probe list: `sort()` without a comparator, `class E extends Error`, `Number` as a value, `+s`, `exec`/`matchAll`, labels, comma operator, `keyof`/`Partial`/`satisfies`, `as const` arrays, `[a, b] = [b, a]`.

**Update** (2026-12-03): M120 (`sort()` without a comparison: `ListMethod::SortDefault`, `Array::sort_by_text`) done. Next from the probe list: `class E extends Error`, `Number` as a value, `+s`, `exec`/`matchAll`, labels, comma operator, `keyof`/`Partial`/`satisfies`, `as const` arrays, `[a, b] = [b, a]`. The `cycles_are_freed` test can fail once in a full run (a `wasm-opt` race between parallel builds): run it alone.

**Update** (2026-12-03): M121 (`class E extends Error`: `TypeDecl::error`, `ExprKind::ErrorFrom`, `Error::from_object`/`downcast`) done. Open: a class that extends an error class, `cause`, `stack`. A pre-existing `unused_parens` rustc warning shows in generated code for `"r" + method()` in a `try` when the method throws. Next from the probe list: `Number` as a value, `+s`, `exec`/`matchAll`, labels, comma operator, `keyof`/`Partial`/`satisfies`, `as const` arrays, `[a, b] = [b, a]`.

**Update** (2026-12-03): M122 (`Number`/`String`/`Boolean` as function values: `callable_value` in `frontend/src/expressions/named_calls.rs`) done. Next from the probe list: `+s`, `exec`/`matchAll`, labels, comma operator, `keyof`/`Partial`/`satisfies`, `as const` arrays, `[a, b] = [b, a]`.

**Update** (2026-12-03): M123 (unary `+x` as `Number(x)`) done. Next from the probe list: `exec`/`matchAll`, labels, comma operator, `keyof`/`Partial`/`satisfies`, `as const` arrays, `[a, b] = [b, a]`.

**Update** (2026-12-03): M124 (regex `exec`/`matchAll` as `string[]`/`string[][]`, no `m.index` yet) done. Next from the probe list: labels, comma operator, `keyof`/`Partial`/`satisfies`, `as const` arrays, `[a, b] = [b, a]`; open for regex: `m.index` (needs a match type), `lastIndex`, replacement functions.

**Update** (2026-12-03): M125 (`[a, b] = [b, a]`: `frontend/src/statements/array_assignment.rs`) done; labels were looked at and put after it (loops carry `on_break`/`on_continue` in codegen; labeled jumps need a marker statement at the start of the loop body, a deep search for jumps to it in `has_break`/`labeled_body`, and a rule for `try`). Next from the probe list: `as const` arrays, `satisfies`, `Partial`, `keyof`, then labels and the comma operator.

**Update** (2026-12-03): M126 (`[...] as const` as a deeply `readonly` array: `checker/src/conversions/asserted.rs`) done. Next from the probe list: `satisfies`, `Partial`, `keyof`, then labels and the comma operator; `as const` on objects and `typeof D[number]` stay open.

**Update** (2026-12-03): M127 (`satisfies`: `ExprKind::Satisfies`, `satisfied` in `checker/src/conversions/asserted.rs`) done. Next from the probe list: `Partial`, `keyof`, then labels and the comma operator.

**Update** (2026-12-03): M128 (`Partial`/`Required`/`Readonly`/`Pick`/`Omit`: `frontend/src/types/derived.rs`, named in the walk of `inline.rs`, members after `inherit`) done. Open: `keyof`, a full value where its `Partial` is wanted, classes as bases. Next from the probe list: `keyof`, labels, the comma operator.

**Update** (2026-12-03): M129 (`n.toString(radix)`: `NumberFn::ToRadix`, `rt-core/src/number/radix.rs`) done; a probe of 30 snippets found these gaps, in rough order: `toPrecision`/`toExponential`, `new Array(n).fill(x)`, `codePointAt`, `Object.assign`, `structuredClone`, `"a" in x` narrowing, `for ... in` over arrays, static blocks, `keyof`, labels, comma operator, `bigint`, call signatures in interfaces, `unknown`, `toLocaleString`.

**Paused** (2026-12-03): after M129 (`toString(radix)`, pushed) the author said to note it and stop. The autonomous run is paused until they say continue. Next when resumed: `toPrecision`/`toExponential`, then `new Array(n).fill(x)`, `codePointAt`, `Object.assign`, `"a" in x` narrowing, `keyof`, labels, the comma operator.

**Update** (2026-12-04): the author said "ok" after the pause; M130 (`toPrecision`/`toExponential`: `rt-core/src/number/exponent.rs`) done. Next: `new Array(n).fill(x)`, `codePointAt`, `Object.assign`, `"a" in x` narrowing, `keyof`, labels, the comma operator.

**Update** (2026-12-04): M131 (`new Array(n).fill(value)`: `NumberFn::Filled`, `Array::filled`) done. Next: `codePointAt`, `Object.assign`, `"a" in x` narrowing, `keyof`, labels, the comma operator.

**Update** (2026-12-04): M132 (`s.codePointAt(i)`) done. Next: `Object.assign`, `"a" in x` narrowing, `keyof`, labels, the comma operator.

**Update** (2026-12-04): M133 (`Object.assign({}, a, b)` as a spread literal: `frontend/src/expressions/object_global.rs`) done. Next: `"a" in x` narrowing, `keyof`, labels, the comma operator, `structuredClone`, static blocks.

**Paused** (2026-12-04): after M133 (`Object.assign({}, a, b)`, pushed) the author said "note it": the autonomous run is paused until they say continue. Next when resumed: `"a" in x` narrowing, then `keyof`, labels, the comma operator, `structuredClone`, static blocks, `for ... in` over arrays.

**Update** (2026-12-04): the author said "ok" after the pause; M134 (`"a" in x` and unions of objects with no `kind`: `checker/expressions/comparisons.rs` `union_in`, `narrow/kind_facts.rs` `in_facts`, `objects/literal.rs` `untagged_member`, `frontend/types/unions.rs`) done. Next: `keyof`, labels, the comma operator, `structuredClone`, static blocks, `for ... in` over arrays.

**Update** (2026-12-04): the author said "ok"; M135 (`keyof T`: `frontend/src/types/keys.rs`, names recorded in `register_type`) done. Open: `keyof` of derived/generic types, `T[keyof T]`, `keyof typeof x`. Next: labels, the comma operator, `structuredClone`, static blocks, `for ... in` over arrays.

**Update** (2026-12-04): the author said "ok"; M136 (labels: `label` field on `Loop`/`ForOf` in `ast` and `typed`, `BreakTo`/`ContinueTo`, `Generator::named`, `checker/statements/returns.rs` `leaves`) done. Next: the comma operator, `structuredClone`, static blocks, `for ... in` over arrays, `bigint`, call signatures in interfaces.

**Update** (2026-12-04): the author said "ok"; M137 (comma operator as a statement and in a `for` update: `frontend/src/statements/assignments.rs`) done. Next: `structuredClone`, static blocks, `for ... in` over arrays, `bigint`, call signatures in interfaces.

**Update** (2026-12-04): the author said "ok"; M138 (`for ... in` over an array: `Method::IndexKeys`) done. Next: `structuredClone`, static blocks, `bigint`, call signatures in interfaces.

**Update** (2026-12-04): the author said "ok"; M139 (`static { }` blocks: `lower/statics.rs` `StaticStep`, `lower/initializer.rs`) done. Next: `structuredClone`, `bigint`, call signatures in interfaces.

**Update** (2026-12-04): the author said "ok"; M140 (`structuredClone` as a typed JSON round trip: `ConsoleMethod::Clone`, `checker/expressions/json_parse.rs` `structured_clone`) done. Differences from JS: sharing inside the value is lost, `NaN`/`Infinity` stop. Next: `bigint`, call signatures in interfaces, a real deep copy if needed.

**Update** (2026-12-04): the author said "ok"; M141 (call signatures in interfaces: `types/signatures.rs` `sole_call_signature`, resolved in `types/aliases.rs`) done. Next: `bigint`, a real deep copy if needed; probe more everyday TS for gaps.

**Update** (2026-12-04): the author said "ok"; a probe of 42 snippets found two everyday gaps, fixed in M142 (`() => ++c`, `b = 2`). Still rejected by the probe, by how common: `unknown`, `Object.freeze`, `static get`, `split(sep, limit)`, `bigint`, enum reverse lookup `C[n]`, generic defaults `<T = number>`, `toLocaleUpperCase`.

**Update** (2026-12-04): the author said "ok"; M143 (`split(sep, limit)`, `toLocaleUpperCase`/`toLocaleLowerCase`) done. Still rejected by the probe: `unknown`, `Object.freeze`, `static get`, `bigint`, enum reverse lookup `C[n]`, generic defaults.

**Update** (2026-12-04): the author said "ok"; M144 (`static get`/`static set`: `lower/statics.rs`, `expressions/statics.rs`) done. Still rejected by the probe: `unknown`, `Object.freeze`, `bigint`, enum reverse lookup `C[n]`, generic defaults.

**Update** (2026-12-04): the author said "ok"; a second probe found gaps; M145 (index signature interface = `Record`) done. Next from that probe, by how common: `#private` names, `class C<T> implements I<T>`, object rest `{ a, ...rest }`, `${obj}` with `toString()`, `Array.isArray`, `n.toLocaleString()`, `a.fill(v, from, to)`, `??=` narrowing on a property.

**Update** (2026-12-04): the author said "ok"; M146 (`#private` names: `frontend/src/private_names.rs` rewrites the oxc tree after parsing; names become `_x`) done. Next from the second probe: `class C<T> implements I<T>`, object rest `{ a, ...rest }`, `${obj}` with `toString()`, `Array.isArray`, `n.toLocaleString()`, `a.fill(v, from, to)`, `??=` narrowing on a property.

**Update** (2026-12-04): the author said "ok"; M147 (`class C<T> implements I<T>`: `implements_applied` in `ast/program.rs`, `ast/generics.rs` `apply_links`) done. Next from the second probe: object rest `{ a, ...rest }`, `${obj}` with `toString()`, `Array.isArray`, `n.toLocaleString()`, `a.fill(v, from, to)`, `??=` narrowing on a property.

**Update** (2026-12-04): the author said "ok"; M148 (`toString()` makes an object text: `checker/expressions/text.rs` `with_to_string`) done. Object rest `{ a, ...rest }` needs the checker (types) and was put after. Next from the second probe: `Array.isArray`, `n.toLocaleString()`, `a.fill(v, from, to)`, `??=` narrowing on a property, object rest.

**Update** (2026-12-04): the author said "ok"; M149 (`fill(v, from, to)` on any array: `ListMethod::Fill`; `Array.isArray`: callee `"Array.isArray"` in `checker/expressions/calls.rs`) done. Next from the second probe: `n.toLocaleString()`, `??=` narrowing on a property, object rest `{ a, ...rest }`.

**Update** (2026-12-04): the author said "ok"; M150 (`n.toLocaleString(locale)`: `NumberFn::ToLocale`, `rt-js` `number_locale`) done. `??=` narrowing on a property is not done on purpose: no property narrowing exists (README "Only variables and parameters are narrowed"). Next: object rest `{ a, ...rest }`, then probe more everyday TS.

**Update** (2026-12-04): the author said "ok"; object rest `{ a, ...rest }` looked at and left (objects are nominal; BRIEF row), only the error says why. Next: probe more everyday TS for gaps (a third probe).

**Update** (2026-12-04): the author said "ok"; a third probe (45 snippets) found gaps; M151 (`reduce` with no first value: `reduce_first`) done. Still rejected, by how common: the third callback parameter `(x, i, arr)`, generic defaults `<T = number>`, `unknown`, `delete` as a value.

**Update** (2026-12-04): the author said "ok"; M152 (the array as the last parameter of an array callback: `with_array` on `ArrayCall`) done. Still rejected from the probe: generic defaults `<T = number>`, `unknown`, `delete` as a value.

**Update** (2026-12-04): the author said "ok"; a fourth probe passed 40 of 45 snippets; M153 (`NaN`/`Infinity`, a map as `[key, value]` pairs: `CollectionMethod::Entries`) done. Still rejected: generic defaults `<T = number>`, `unknown`, `delete` as a value, `Array(n)` without `new`, `substr`.

**Update** (2026-12-05): the author said "ok"; larger programs were tried (LRU, graph, emitter, bank, tokenizer, inventory); M154 (a type parameter as a `Map`/`Set` key) done. Gaps found, next in order: getters/setters in a base class, `===` between functions, `(out[k] ??= []).push(x)` (`??=` as a value), `map.keys().next().value`. Lesson: run `cargo test --no-fail-fast` before pushing.

**Update** (2026-12-05): the author said "ok"; M155 (getters/setters in a base class and as interface properties: `base_interface` in `types/subclass.rs`, `difference` in `checker/objects/implements.rs`, `trait_bodies`) done. Next: `===` between functions, `??=` as a value, `map.keys().next().value`.

**Update** (2026-12-05): the author said "ok"; M156 (`===` between functions) done. Next: `??=` as a value (`(out[k] ??= []).push(x)`), `map.keys().next().value`.

**Update** (2026-12-05): the author said "ok"; M157 (`??=` on a record slot and as a value: `frontend/statements/compound.rs` `pure`, `expressions/effects.rs` `nullish_value`) done. Next: `map.keys().next().value`, then a fresh probe.

**Update** (2026-12-05): the author said "ok"; M158 (`map.keys().next().value`: `first_of_view` in `frontend/expressions/access.rs`) done. Open: `Set.values()`/`keys()`. Next: a fresh probe of everyday TS.

**Paused** (2026-12-05): after M158 (`map.keys().next().value`, pushed) the author said "note it": the autonomous run is paused until they say continue. Next when resumed: a fresh probe of everyday TS; known gaps: `Set.values()`/`keys()`, generic defaults `<T = number>`, `unknown`, `delete` as a value, `substr`, `Array(n)` without `new`. `async` stays off until they ask.

**Update** (2026-12-05): the author said "continue"; a fifth probe (45 snippets) found: `never` return type, generic defaults, `Object.fromEntries`, spread of a tuple into a call, `bigint`, `unknown`, `as unknown as`, `==` in loose form. M159 (`substr`, `set.values()`/`keys()`) done. Next: `never`, generic defaults, `Object.fromEntries`, spreading a tuple in a call.

**Update** (2026-12-05): the author said "ok"; M160 (generic defaults `<T = number>`: `parameter_defaults` in `lower/functions.rs`, `Lowerer::generic_defaults`, `types/annotations.rs`) done. Next from the fifth probe: `Object.fromEntries`, spreading a tuple into a call, `never`.

**Update** (2026-12-05): the author said "ok"; M161 (`Object.fromEntries`, `new Map(pairs)`: `from_entries` in `checker/expressions/record_literal.rs`, `map_from_list`, `Map::from_pairs`) done. Next from the fifth probe: spreading a tuple into a call, `never`.

**Update** (2026-12-05): the author said "ok"; M162 (a tuple spread into a call: `spread_tuple` in `checker/expressions/calls.rs`) done. Next from the fifth probe: `never`; also `Math.max(...tuple)`.

**Update** (2026-12-05): the author said "ok"; M163 (`never` return type: `Type::Never`, `diverging_key`, `convert` accepts it, codegen wraps the call) done. The fifth probe's list is finished except `bigint`, `unknown`, `as unknown as`, `Math.max(...tuple)`. Next: a sixth probe of everyday TS.

**Update** (2026-12-05): the author said "ok"; a sixth probe (50 snippets) found gaps, most common first: a local function that calls itself (nested `function g` or `const g = (...) => ... g(...)`: needs lambda lifting of captured variables, or a cell with a cycle), computed keys `{ [k]: 1 }`, nested destructuring `{ p: { x } }`, number-literal unions `1 | 2 | 3`, `A & B`, `typeof x` types, overloads, `in` on a plain interface. M164 (`toSorted`, `toReversed`) done.

**Update** (2026-12-05): the author said "ok"; M165 (computed keys in a `Record` literal: `Property::computed`, `record_literal`) done. Next from the sixth probe: nested destructuring `{ p: { x } }`, number-literal unions, `A & B`, `typeof x` types, overloads, self-recursive local functions (design needed).

**Update** (2026-12-05): the author said "ok"; M166 (nested destructuring: `bound_names` recursive, `part` in `statements/pattern_parts.rs`) done. Next from the sixth probe: number-literal unions `1 | 2 | 3`, `A & B`, `typeof x` types, overloads, self-recursive local functions (design needed).

**Update** (2026-12-05): the author said "ok"; M167 (number literal types as `number`: `is_number_literal` in `frontend/types/annotations.rs`) done. Next from the sixth probe: `A & B`, `typeof x` types, `A["a"]`, overloads, self-recursive local functions (design needed).

**Update** (2026-12-05): the author said "ok"; M168 (`A & B`: `name_intersection` in `types/derived.rs`, `Utility::Intersect`) done. Next from the sixth probe: `typeof x` and `A["a"]` as types, overloads, self-recursive local functions (design needed).

**Update** (2026-12-05): the author said "ok"; M169 (local functions and self-recursive arrows: `statements/nested_functions.rs`, `Body::Placeholder`, `predeclare_all` declares local function names) done; each call of the enclosing function leaks a closure cycle (README says so). Skipped on purpose: `typeof x` and `A["a"]` types (they need types known before the declarations are lowered), overloads. Next: a seventh probe, or the leak (a weak self-reference when the function does not escape).

**Update** (2026-12-05): the author said "ok"; a seventh probe (53 snippets) passed all but a few; M170 (`Array.of`, `void x;`) done. Still rejected: `toSpliced`/`with` (need real list methods), `normalize`, `unknown`, `every(Number.isInteger)`, a local `enum`, `copyWithin`. Next: those, or the closure-cycle leak of M169.

**Update** (2026-12-05): the author said "ok"; M171 (`with`, `toSpliced` as real list methods) done. Still rejected from the seventh probe: `normalize`, `unknown`, `every(Number.isInteger)`, a local `enum`, `copyWithin`. Next: those, or the closure-cycle leak of M169.

**Update** (2026-12-05): the author said "ok"; M172 (`Math.floor`, `Number.isInteger` as function values: `value_arrow`) done. Still rejected from the seventh probe: `normalize`, `unknown`, a local `enum`, `copyWithin`. Next: those, or the closure-cycle leak of M169.

**Update** (2026-12-05): the `cycles_are_freed` flake was a `wasm-pack` race (`wasm-opt: No such file or directory` when parallel builds fetch the tool); `build` in `crates/cli/tests/run/main.rs` now retries once on exactly that error. If another test flakes in a full run, read its output for this before suspecting tsrs.

**Update** (2026-12-05): the M169 leak is fixed for local functions that are only called (`Arrow::weak_self`, `find_weak_locals`); used as a value they still leak. Still rejected from the seventh probe: `normalize`, `unknown`, a local `enum`, `copyWithin`.

**Update** (2026-12-05): the author said "ok"; M173 (`enum` inside a function, `declare_enum` called from `statements/dispatch.rs`) done. Still rejected from the seventh probe: `normalize`, `unknown`, `copyWithin`.

**Update** (2026-12-05): the author said "ok"; an eighth probe (60 snippets) found: type predicates (done, M174), boolean literal tags `{ ok: true } | { ok: false }`, untyped nested object literals `{ a: 1, b: { c: 2 } }`, narrowing by assignment (`let x: number | string = 1`), `Math.max(...a, 0)`, `typeof` as a value, `array.toString()`. Still open from the seventh: `normalize`, `unknown`, `copyWithin`. Next: boolean literal tags, nested object literals.

**Update** (2026-12-05): the author said "ok"; M175 (the tag of an object union may be `kind`, `type`, `tag`, `status` or `variant`: `TAG_NAMES`, `TypeDecl::tag_field`, `union_field`) done. Next: boolean tags (`{ ok: true; v: number } | { ok: false; e: string }`), nested untyped object literals, narrowing by assignment.

**Update** (2026-12-05): the author said "ok"; M176 (boolean tags `{ ok: true } | { ok: false }`: `TypeDecl::tag_boolean`, `tag_value`, `flag_index`) done. `Result` is a reserved type name (a user cannot declare `type Result`). Next from the eighth probe: nested untyped object literals `{ a: 1, b: { c: 2 } }`, narrowing by assignment, `Math.max(...a, 0)`, numeric tags.

**Update** (2026-12-05): the author said "ok"; M177 (`type Result`, `class Box`, `interface Cell`... allowed: `RUST_ONLY_TYPES`, renamed through `claim`) done. Next from the eighth probe: nested untyped object literals `{ a: 1, b: { c: 2 } }`, narrowing by assignment, `Math.max(...a, 0)`, numeric tags.

**Update** (2026-12-05): the author said "ok"; M178 (object literals with no type written: `checker/src/objects/anonymous.rs`, `__LitN`, `pending_types`) done. Next from the eighth probe: narrowing by assignment (`let x: number | string = 1`), `Math.max(...a, 0)`, `typeof` as a value, `array.toString()`, numeric tags; a literal does not fit an interface parameter (objects are nominal).

**Update** (2026-12-05): the author said "ok"; narrowing by assignment was already working; M179 (`Math.max(...a, 0)`) done. Still rejected from the eighth probe: `typeof` as a value, `array.toString()` / `String(array)` / `${array}`, numeric tags `code: 1 | 2` (accepted as number), `normalize`, `copyWithin`, `unknown`. Next: `array.toString()` and text of arrays, then a ninth probe.

**Update** (2026-12-05): the author said "ok"; M180 (an array as text: `toString()`, `String(a)`, `${a}`, `"x" + a`) done. Still rejected from the eighth probe: `typeof` as a value, `normalize`, `copyWithin`, `unknown`. Next: a ninth probe of everyday TS.

**Update** (2026-12-05): the author said "ok"; a ninth probe (65 snippets) found: default values on arrow parameters `(k = 2) =>` (needs optional parameters in function types), `switch (true)`, `||=`/`&&=` on numbers, `Math.max.apply`, `unknown`/`object` types, `new Array(3).length`, computed number keys in an untyped literal. M181 (regex `replace` with a function: the match only) done. Next: `switch (true)`, arrow defaults.

**Update** (2026-12-05): the author said "ok"; M182 (`switch (true)`: `frontend/src/statements/switch_true.rs`, lowered to an `if` chain) done. Next from the ninth probe: arrow defaults `(k = 2) =>`, `||=`/`&&=` on numbers, `Math.max.apply`, `unknown`.

**Update** (2026-12-05): the author said "ok"; `&&=` on numbers skipped (rare, against the boolean-only `&&`). Six realistic programs found three gaps; M183 (`includes` on enums, `[a, b] as const` as a tuple) done. Open: a default value using an earlier parameter (`b = a`), arrow defaults, `unknown`, `Math.max.apply`.

**Update** (2026-12-05): the author said "ok"; a default using an earlier parameter was declined (see BRIEF M184 row); a tenth probe found `T | undefined` as text; M184 done (`${o.a}` gives "undefined"). Still open: arrow defaults, `unknown`/`any`, `asserts`, `new Error(m, { cause })`, `Error.stack`, `Object.values` of an untyped literal, generic arrow functions.

**Update** (2026-12-05): the author said "ok"; `cause`/`stack` skipped (they need `unknown`). M185 (generic arrow functions in a top-level const) done. Open: arrow defaults, `unknown`/`any`, `asserts`, generic arrows inside functions.

**Update** (2026-12-05): the author said "ok"; `unknown` declined (the `catch (e: unknown)` use already works). A probe of eight larger programs found `this` return types, generic methods in interfaces (Visitor<R>), recursive `type Json`, generators. M186 (`this` return type) done. Open: generic interface methods, recursive aliases, generators, arrow defaults, `asserts`.

**Update** (2026-12-05): the author said "ok"; generic interface methods left (they conflict with `dyn Trait`). A survey of 205 built-in calls (`scratchpad/api`, regenerate by listing calls in a loop) found 44 rejected; M187 did the cheap ones. Next from that survey: `Object.entries(r)` as a value, `a.length = 0`, `encodeURIComponent`/`decodeURIComponent`, `SyntaxError` and the other error classes, `Set` union/intersection/difference, `Math.asinh` family, `RegExp.source`/`flags`.

**Update** (2026-12-05): the author said "ok"; M188 (`Object.entries(r)` as a value) done. Next from the survey: `a.length = 0`, `encodeURIComponent`/`decodeURIComponent`, the other error classes, `Set` union/intersection/difference, `Math.asinh` family, `RegExp.source`/`flags`.

**Update** (2026-12-05): the author said "ok"; M189 (`a.length = n`) done. Next from the survey: `encodeURIComponent`/`decodeURIComponent`, the other error classes, `Set` union/intersection/difference, `Math.asinh` family, `RegExp.source`/`flags`.

**Update** (2026-12-05): the author said "ok"; M190 (`encodeURIComponent` and friends) done. Next from the survey: the other error classes (`SyntaxError`, `EvalError`, `URIError`), `Set` union/intersection/difference, `Math.asinh` family, `RegExp.source`/`flags`.

**Update** (2026-12-05): the author said "ok"; M191 (`SyntaxError`, `EvalError`, `URIError`; catchable `URIError` from the URI functions: `NumberFn::may_throw`) done. Next from the survey: `Set` union/intersection/difference, `Math.asinh` family, `RegExp.source`/`flags`.

**Update** (2026-12-05): the author said "ok"; M192 (`Set` union, intersection, difference and friends) done. Next from the survey: `Math.asinh` family, `RegExp.source`/`flags`, `a.keys()`/`values()`/`entries()` outside a loop.

**Update** (2026-12-05): the author said "ok"; M193 (`RegExp.source`/`flags`/flag properties/`lastIndex` read) done. Open: writing `lastIndex`. Next from the survey: `a.keys()`/`values()`/`entries()` outside a loop, `Math.asinh` family, `String.raw`, `Map.groupBy`, `globalThis`.

**Update** (2026-12-05): the author said "ok"; M194 (`keys`/`values`/`entries` of arrays as lists, `set.entries()`) done. Next from the survey: `Math.asinh` family, `String.raw`, `Map.groupBy`, `globalThis`; writing `RegExp.lastIndex`.

**Update** (2026-12-05): the author said "ok"; M195 (`regexp.lastIndex = n`) done. Next from the survey: `Math.asinh` family, `String.raw`, `Map.groupBy`, `globalThis`; then a fresh probe of everyday TS.

**Update** (2026-12-05): the author said "ok"; a tenth probe (scratchpad `p10`) found `(m[k] ||= []).push(x)`; M196 (`||=` with a list/object/new as `??=`) done. Still rejected from it, by how common: `as const` on objects and `Object.freeze`, overloads, property narrowing after `??=`. Next: `as const` objects.

**Update** (2026-12-05): the author said "ok"; M197 (`{ ... } as const`) done. Still rejected from the tenth probe: `Object.freeze`, overloads, property narrowing after `??=`. Next: `Object.freeze(literal)` as the same readonly object, or a fresh probe.

**Update** (2026-12-05): the author said "ok"; M198 (`Object.freeze` of a literal, shallow) done. Next: overloads or property narrowing need a design; otherwise a fresh probe of everyday TS.

**Update** (2026-12-05): the author said "ok"; an eleventh probe (scratchpad `p11`, 55 snippets) passed 42; M199 (inline object types naming a type parameter) done. Found but not yet done: `Array.from({ length: n }, () => ...)` rejects a callback with no parameters ("write `_`"), `for (const k in r) s += r[k]` gives `number | undefined`, `Object.values(Enum)`/`Object.keys(Enum)`, a generic helper called with an arrow that has no written result type. Next: those, in that order.

**Update** (2026-12-05): the author said "ok"; M200 (arrow callbacks with no parameters: `a.map(() => 0)`, `Array.from({ length: n }, () => ...)`) done. Next from the eleventh probe: `for (const k in r) s += r[k]` gives `number | undefined`, `Object.values(Enum)`/`Object.keys(Enum)`, a generic helper called with an arrow that has no written result type.

**Update** (2026-12-05): the author said "ok"; M201 (`r[k]` inside `for (const k in r)` is a value; the loop skips deleted keys) done. Next from the eleventh probe: `Object.values(Enum)`/`Object.keys(Enum)`, a generic helper called with an arrow that has no written result type.

**Update** (2026-12-05): the author said "ok"; M202 (a generic helper called with an arrow that has no written result type: `arrow_result` in `checker/expressions/generics.rs`) done. Next from the eleventh probe: `Object.values(Enum)`/`Object.keys(Enum)`; then a fresh probe.

**Update** (2026-12-05): the author said "ok"; M203 (`Object.keys`/`Object.values` of a text enum: `enum_listing` in `frontend/expressions/object_global.rs`) done; the eleventh probe is finished. Next: a twelfth probe of everyday TS. A run test with an `enum` needs `"transpile": true` in its cases file.

**Update** (2026-12-05): the author said "ok"; a twelfth probe (57 snippets) passed all but a few; M204 (a `switch` naming every member of a number enum is exhaustive) done. Still rejected: `readonly [a, b]` tuple types, `interface C extends B<number>` (generic base), `this` in an object-literal method.

**Update** (2026-12-05): the author said "ok"; M205 (`readonly [a, b]` as the plain tuple type) done. Still rejected from the twelfth probe: `interface C extends B<number>` (generic base), `this` in an object-literal method.

**Update** (2026-12-05): the author said "ok"; M206 (interface `extends` of a generic interface: `parent_args`, `inherit` substitutes the parent's types; the child is not also its parent) done. The twelfth probe is finished except `this` in an object-literal method. Next: a thirteenth probe.

**Update** (2026-12-05): the author said "ok"; a thirteenth probe (eight realistic programs: emitter, state machine, tokenizer/parser, inventory, matrix, LRU, graph, pipeline) built 6 and matched Node; M207 (`switch` on any value; a plain interface field `kind: "a" | "b"`) done. Still rejected: a rest parameter in a generic function. Next: that, then another probe.

**Update** (2026-12-05): the author said "ok"; M208 (a rest parameter in a generic function: `paired` in `checker/expressions/generics.rs`) done; the thirteenth probe is finished. Next: a fourteenth probe of realistic programs (parsers, reducers, a todo app with the DOM, a game loop).

**Update** (2026-12-05): the author said "ok"; a fourteenth probe (reducer, game of life, text wrap, bank, DOM todo) matched Node on four; M209 (`innerHTML`) done. Next candidates: `replaceChildren`, `insertAdjacentHTML`, more DOM probes, then a fifteenth probe.

**Update** (2026-12-05): the author said "ok"; a fifteenth probe of DOM programs (form, tabs, modal, table; scratchpad `p15`) found many missing everyday DOM members; M210 (`document.body`, `append`, `prepend`, `replaceChildren`) done. Next, by how common: `disabled`/`hidden`/`dataset` and `HTMLButtonElement`/`HTMLFormElement`, `children`, `cloneNode`, `after`/`before`, `window.setTimeout`, `getBoundingClientRect`, `localStorage`.

**Update** (2026-12-05): the author said "ok"; M211 (`disabled`, `hidden`, other element type names as `HTMLElement`) done. Still missing from the DOM probe: `children`, `cloneNode`, `after`/`before`, `dataset`, `window.setTimeout`, `getBoundingClientRect`, `localStorage`, `insertAdjacentHTML`.

**Update** (2026-12-05): the author said "ok"; M212 (`window.setTimeout` and the other timers) done. Still missing from the DOM probe: `children`, `cloneNode`, `after`/`before`, `dataset`, `getBoundingClientRect`, `localStorage`, `insertAdjacentHTML`.

**Flake note, resolved** (2026-12-05): `browser::page_matches_js_in_chrome` failed in two full `--ignored` runs (M212 and M224) and never alone. Cause found in the saved output (the harness shows the script's message in the cargo output, not in the panic): step 42, `settle .start`, the JS page ran the 150 ms timeout after only 2 of the 3 quick 5 ms ticks, the Wasm page after all 3: on a busy machine two independent timers change order. The late timer in `tests/dom/page.ts` is now 1000 ms and the two `settle` waits 1300 ms. If a step of this test differs again, read the `expected`/`actual` lines near `page, step N` in the cargo output before blaming a change.

**Update** (2026-12-05): the author said "continue work on missing you mention"; M213 (`after`, `before`, `cloneNode`) done. Still missing from the DOM probe: `children`, `dataset`, `getBoundingClientRect`, `localStorage`, `insertAdjacentHTML`.

**Update** (2026-12-05): M214 (`children` as a snapshot array, `childElementCount`, `firstElementChild`, `lastElementChild`, `nextElementSibling`, `previousElementSibling`) done. Still missing from the DOM probe: `dataset`, `getBoundingClientRect`, `localStorage`, `insertAdjacentHTML`.

**Update** (2026-12-05): M215 (`insertAdjacentHTML`) done. Still missing from the DOM probe: `dataset`, `getBoundingClientRect`, `localStorage`.

**Update** (2026-12-05): the author said "ok"; M216 (`localStorage`, `sessionStorage`) done. Still missing from the DOM probe: `dataset`, `getBoundingClientRect`/`offsetHeight`.

**Update** (2026-12-05): the author said "ok"; M217 (layout reads: `offsetWidth`, `clientHeight`, `scrollTop` and the like, read only) done. Still missing from the DOM probe: `getBoundingClientRect` (needs a rectangle type like `KeyboardEvent`: `Type::KeyboardEvent` is the model), assigning `scrollTop`, `scrollIntoView`, `dataset`.

**Update** (2026-12-05): the author said "ok"; M218 (`getBoundingClientRect`, `DOMRect`: `Type::Rect`) done. Still missing from the DOM probe: assigning `scrollTop`, `scrollIntoView`, `dataset`.

**Update** (2026-12-05): the author said "ok"; M219 (`scrollTop`/`scrollLeft` writes, `scrollIntoView()`) done. The DOM probe list is finished except `dataset` (left out on purpose). Next: a fresh probe of everyday TS that is not about the DOM.

**Update** (2026-12-05): the author said "ok"; a sixteenth probe (scratchpad `p16`, 49 snippets) found gaps; M220 (`x: never` parameters) done. M221 (a rest parameter after a default or optional parameter: `arguments_with_rest` fills the left-out defaults) done. Still rejected from the probe, by how common: `flat(depth)`, `static` in a generic class, overloads, getters in an object literal, generators, tagged templates, `Intl`, enum reverse lookup.

**Update** (2026-12-05): the author said "ok"; M222 (`flat(depth)`: `flat_deep` in `checker/expressions/array_methods.rs`) done. Still rejected from the sixteenth probe: `static` in a generic class, overloads, getters in an object literal, generators, tagged templates, `Intl`, enum reverse lookup.

**Update** (2026-12-05): the author said "ok"; M223 (`Level[1]` with a literal that a member has is a `string`: `is_member_value` in `checker/expressions/enums.rs`) done; reverse lookup itself existed since M70. Still rejected from the sixteenth probe: `static` in a generic class, overloads, getters in an object literal, generators, tagged templates, `Intl`.

**Update** (2026-12-05): the author said "ok"; a seventeenth probe (scratchpad `p17`, `p17b`: 15 realistic programs, 10 compared and all matched Node) found few gaps; M224 (`Array.from(items, fn)`) done. Still rejected from it: a mixed array literal `[1, "a"]` (a `(number | string)[]`), a generic arrow function inside a function, typed arrays (`Float64Array`), `this` in a default parameter.

**Paused** (2026-12-05): after M224 (`Array.from(items, fn)`, pushed with the page-test timer fix) the author said "note it": the autonomous run is paused until they say continue. Done since M214: M215 to M219 (DOM: `insertAdjacentHTML`, `localStorage`/`sessionStorage`, layout reads, `getBoundingClientRect`/`DOMRect`, scroll writes and `scrollIntoView`), M220 (`never` parameters), M221 (rest after a default), M222 (`flat(depth)`), M223 (`Level[1]` as a string), M224. Next when resumed: a mixed array literal `[1, "a"]` as `(number | string)[]`, then a generic arrow function inside a function, typed arrays (`Float64Array`), `this` in a default parameter; then bigger designs (overloads, `static` in a generic class, getters in an object literal, generators). Left out on purpose: `dataset`, `async`. Check that the docs edits of a milestone really landed before reporting it (M220 once went out without them).

**Target noted** (2026-12-05, while paused): the author said the project should compile a source tree (vanilla JS or TS, many files), not only one file. Written to `project-source-target.md`, `docs/BRIEF.md` and `docs/STATUS.md`. Not started; plan it first (see [[project-source-target]]) when they say continue.

**Update** (2026-12-05): the author said "I just want it basic `const x = 5; console.log(x);`" (while paused, after pasting the top-level statement error): M225 (statements at the top level: `Initial::Run` in `frontend/lower/top_level.rs` and `initializer.rs`) done. This is the first piece of the source-tree target ([[project-source-target]]); next pieces: folder and `tsconfig.json` input, `.js` with JSDoc types. The run is otherwise still paused.

**Paused** (2026-12-05): the author said "note it". Done since M225 (all UNCOMMITTED, the author said "please don't auto commit at currently until I ask"): `--watch` on `build`, M226 (a function with no `return value` is `void`), M227 (`let a = null` typed from later assignments, unions, `null`/`undefined`, lone null), a union-in-`T | null | undefined` codegen fix (`unions/convert.rs`), M228 (top-level `const` destructuring), M229 (`export const` values as live bindings, `cli/src/compile/values.rs`). Check round was `ok` for fmt, clippy, unit and endtoend after M229; `tsc` fails only on the author's scratch file `examples/test_5_dec_26.ts` (an untyped parameter): do not touch that file. Next when told to continue: commit when asked; a table of every TS handbook feature (ok/rejected) was offered; open gaps: default and namespace imports, folder or `tsconfig.json` input and `.js` input ([[project-source-target]]), `x = f()` for a null start, mixed array literal `[1, "a"]`, generic arrow inside a function, typed arrays, exported `let`/arrays/objects. `async` stays off until asked. See [[feedback-no-auto-commit]].


**Update** (2026-12-05): M226 to M229 and `--watch` were committed and pushed (cc1b9f9) when the author said "commit push". Then M230 (default imports and `import * as`: `lower/default_export.rs`, `namespaces.rs`) done, UNCOMMITTED until they ask ([[feedback-no-auto-commit]]). Next in the plan: `tsrs check <file>`, folder or `tsconfig.json` input, `.js` input with JSDoc types (design first), export lists `export { a }`.

**Update** (2026-12-05): M231 (export lists, `lower/export_lists.rs`) done, UNCOMMITTED. The author pasted `export { parentUser }` from `examples/test_5_dec_26.ts`: it now gives an honest error (an object cannot be exported to JavaScript yet). Possible next: objects across the export boundary, or let an entry export list name types or values the JavaScript side does not need.
