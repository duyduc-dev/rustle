# Where the code is

Each file does one job, and its first lines (`//!`) say which. In a folder,
`mod.rs` only lists the files and passes their items on: `mod a;` brings in
`a.rs`, and `use a::*;` makes its items visible to the rest of the crate, much
like a TS `index.ts` with `export * from "./a"`.

Most of the compiler is one type per crate (`Lowerer`, `Checker`, `Generator`)
whose methods are spread over files: each `impl` block adds some methods, like
splitting a TS class across files.

## `crates/frontend/src`: parse and build our syntax tree

| Where | What |
|---|---|
| `ast/` | Our own syntax tree: only what tsrs supports, with names already resolved. Files: `console`, `dom`, `expressions`, `files`, `math`, `numbers`, `operators`, `program`, `renamed`, `statements`, `types` |
| `diagnostic.rs` | Error messages, with their place in the source. |
| `modules/` | The files of a program: following `import`, and the order they run in. Files: `load`, `paths`, `requests`, `source` |
| `expressions/` | Expressions. Files: `access`, `arguments`, `array_object`, `arrows`, `assertions`, `calls`, `conditional`, `console`, `dispatch`, `document`, `math`, `names`, `numbers`, `objects`, `named_calls`, `operator_kinds`, `operators`, `optional`, `queries`, `statics`, `unsupported` |
| `lower/` | Converts oxc's syntax tree into ours ("lowering"). Files: `const_functions`, `defaults`, `early_calls`, `exports`, `function_body`, `functions`, `globals`, `imports`, `initializer`, `lowerer`, `program`, `reserved`, `setup`, `statics`, `top_level` |
| `parse.rs` | Parses the files with oxc and lowers them into one program. |
| `scope/` | Which declaration each name means. Files: `declare`, `lookup`, `visible` |
| `statements/` | Statements. Files: `assignments`, `compound`, `declarations`, `destructure`, `dispatch`, `do_while`, `loops`, `pattern_parts`, `switch`, `throw` |
| `types/` | Types: annotations, and the interfaces, classes and `type` names of a file. Files: `accessors`, `aliases`, `annotations`, `classes`, `collections`, `objects`, `register`, `reserved`, `signatures`, `unions` |

## `crates/checker/src`: check types

| Where | What |
|---|---|
| `closures/` | Arrow functions and function values. Files: `array_calls`, `arrows`, `callback_types`, `calls`, `context`, `each_entry`, `returns`, `sort` |
| `conversions/` | Making a value fit the type that is wanted. Files: `ambiguous`, `asserted`, `coalesce`, `convert`, `defaulted`, `elements`, `expect`, `fallback`, `nullable`, `readonly`, `texts`, `unions` |
| `diagnostics.rs` | Error messages, with help, for a value used before a check. |
| `dom/` | The page: `document`, elements, and listeners. Files: `document`, `helpers`, `methods`, `parts`, `properties`, `queries`, `timers` |
| `expressions/` | Expressions. Files: `array_methods`, `arrays`, `at`, `binary`, `calls`, `collections`, `comparisons`, `conditional`, `conditions`, `console`, `fitted`, `list_methods`, `literals`, `math`, `methods`, `numbers`, `operand_types`, `operands`, `operator_helpers`, `optional`, `or_value`, `string_methods`, `text`, `text_comparisons`, `unary`, `value`, `variables` |
| `functions.rs` | Functions and methods. |
| `inference.rs` | The type of a variable that writes none. |
| `narrow/` | Narrowing: what a variable can still hold at each point. Files: `combine`, `facts`, `flow`, `kind_facts`, `kinds` |
| `objects/` | Interfaces, classes and objects. Files: `accessors`, `assign`, `construction`, `constructor`, `declaration`, `info`, `literal`, `members`, `spread`, `tagged` |
| `program.rs` | Checks a whole file: its types and functions. |
| `state.rs` | What the checker knows while it works, and reporting errors. |
| `statements/` | Statements. Files: `assign`, `branches`, `counters`, `declare`, `dispatch`, `for_of`, `globals`, `iterable`, `loops`, `returns` |
| `switch/` | `switch`. Files: `after`, `bodies`, `cases`, `numbers`, `returns`, `statement`, `subject`, `texts` |
| `type_name.rs` | How a type is written in source. |
| `typed/` | The typed tree: what the checker produces and `codegen` consumes. Files: `collections`, `expr`, `expressions`, `lists`, `program`, `statements`, `strings`, `whole` |

## `crates/codegen/src`: write Rust

| Where | What |
|---|---|
| `closures/` | Arrow functions and array methods. Files: `array_calls`, `body`, `each_entry`, `stored` |
| `console/` | `console`: a call, and how each type of the file is printed. Files: `call`, `impls` |
| `dom/` | Calls into the browser runtime, `__web`. Files: `calls`, `names`, `parts` |
| `expressions/` | Expressions. Files: `binary`, `bitwise`, `calls`, `collections`, `conditional`, `counters`, `dispatch`, `groups`, `lent`, `lists`, `literals`, `maps`, `math`, `nullable`, `numbers`, `operators`, `optional`, `or_value`, `ownership`, `places`, `precedence`, `strings`, `truthy`, `variables` |
| `functions/` | Rust functions and their first and last lines. Files: `arrays`, `cells`, `function`, `nothing`, `path`, `wrapper`, `wrapper_params` |
| `generator.rs` | The state of code generation, and writing lines of text. |
| `helpers.rs` | Rust text of the small functions that a generated file may need. |
| `math_helpers.rs` | Rust text of the helpers behind `Math`, where Rust's own functions behave differently from JavaScript's. |
| `names.rs` | The Rust spelling of source names. |
| `needs.rs` | What the generated file turns out to need: runtime types, imports and helpers. |
| `objects/` | Interfaces and classes, which become structs. Files: `members`, `spread`, `structs` |
| `program/` | The generated file as a whole. Files: `generate`, `globals`, `header`, `helper_functions`, `marks`, `output`, `setup` |
| `recursion/` | Finds the places where generated code could overflow the stack. Files: `calls`, `graph`, `memory`, `types` |
| `statements/` | Statements. Files: `assign`, `branches`, `declare`, `dispatch`, `for_of`, `jumps`, `loops`, `once`, `simple` |
| `stops.rs` | The `__stops.rs` module written into generated crates. |
| `switch.rs` | `switch` on the `kind` of a union, written as `match`. |
| `number_switch.rs` | `switch` on a number. |
| `text_switch.rs` | `switch` on a string. |
| `types/` | How source types are written in Rust. Files: `kinds`, `text` |
| `unions/` | Unions, which become Rust enums. Files: `access`, `convert`, `declare`, `members`, `names` |
| `walk/` | Questions answered by walking the typed tree. Files: `children`, `names`, `statements` |

## `crates/cli/src`: the `tsrs` command

| Where | What |
|---|---|
| `args.rs` | Reading the command line. |
| `compile/` | `tsrs build`: from a source file to a Wasm package. Files: `build`, `crate_files`, `manifest`, `options`, `page`, `paths`, `runtime/`, `sources`, `translate`, `wasm_pack` |
| `main.rs` | The `tsrs` command line tool. |
| `rustc.rs` | Adds the source line to what `rustc` says about generated code. |
| `serve/` | `tsrs serve`: watches, serves the build folder to the browser, and loads the page again after each build. Files: `files`, `request`, `respond`, `tests` |
| `watch.rs` | `tsrs watch`: builds again whenever a source file changes. |

## `crates/rt-core/src`: runtime library copied into generated crates

| Where | What |
|---|---|
| `array/` | The array part of the runtime, one file for each job (its files are listed below). |
| `array/at.rs` | `at`, `lastIndexOf` and `flat`. |
| `array/copy.rs` | New arrays from old ones, `slice` and `concat`, and `reverse`. |
| `array/extremes.rs` | `Math.max(...a)` and `Math.min(...a)` of a list of numbers. |
| `array/iter.rs` | `for ... of` over an array. |
| `array/join.rs` | `join`. |
| `array/lend.rs` | What passing an array to JavaScript needs to know about it. |
| `array/methods.rs` | Array methods that take a callback. |
| `array/mod.rs` | `Array`, a JavaScript array. |
| `array/range.rs` | `Array.from({ length: n }, ...)`: the list of numbers it counts through. |
| `array/search.rs` | Looking for a value in an array: `indexOf` and `includes`. |
| `array/sort.rs` | `sort`. |
| `array/splice.rs` | `splice`. |
| `array/timsort.rs` | V8's sort, a port of its TimSort. With a comparison that is not consistent |
| `array/timsort_gallop.rs` | Galloping search of V8's TimSort: where an item goes in a sorted run. |
| `array/timsort_high.rs` | V8's TimSort: merging when the second run is the shorter. It is copied aside, and |
| `array/timsort_low.rs` | V8's TimSort: merging when the first run is the shorter. It is copied aside, and |
| `captured.rs` | `Captured`, a value held by a closure. |
| `chained.rs` | `Chained`, a field that leads on to more objects. |
| `error.rs` | `Error`, `RangeError` and `TypeError`: what `throw` throws and `catch` gets. |
| `field.rs` | `Field`, a value that can be changed through a shared handle. |
| `gc/` | The gc part of the runtime, one file for each job (its files are listed below). |
| `gc/collect.rs` | The collection itself: see `gc`. |
| `gc/containers.rs` | Arrays, maps, sets and fields, as the collector sees them. |
| `gc/mod.rs` | Objects that refer to each other in a cycle are never freed by reference |
| `global.rs` | `Global`, a variable declared at the top of the file. |
| `hash.rs` | A quick hash for the keys of maps and sets. |
| `index.rs` | Array and string indexes. |
| `key.rs` | What can be a key of a `Map` or a member of a `Set`. |
| `map.rs` | `Map`, a JavaScript map. |
| `number/` | The number part of the runtime, one file for each job (its files are listed below). |
| `number/format.rs` | `toFixed`. |
| `number/mod.rs` | The `number` part of the runtime. |
| `number/parse.rs` | Reading numbers from text: `Number`, `parseFloat` and `parseInt`. |
| `record.rs` | `Record`, an object used as a dictionary: `Record<string, V>`, |
| `release.rs` | Freeing long chains without deep recursion. |
| `same.rs` | `===` between the items of arrays. |
| `set.rs` | `Set`, a JavaScript set. |
| `string/` | The string part of the runtime, one file for each job (its files are listed below). |
| `string/at.rs` | `charAt`, `at` and `substring`. |
| `string/case.rs` | `toUpperCase` and `toLowerCase`. |
| `string/case_exceptions.rs` | The letters whose case V8 does not change, but Rust's newer Unicode data does. |
| `string/edit.rs` | Making new strings: `replace`, `repeat` and `padStart`. |
| `string/literal.rs` | String literals, each made only once. |
| `string/methods.rs` | Reading parts of a string: `s[i]`, `charCodeAt` and `slice`. |
| `string/mod.rs` | `Str`, a string that behaves like a JavaScript string. |
| `string/order.rs` | `<` and the like between strings. |
| `string/search.rs` | Finding text: `indexOf`, `includes`, `startsWith` and `endsWith`. |
| `string/split.rs` | Taking a string apart: `split` and `trim`. |
| `string/traits.rs` | Comparing strings, and turning values into them. |
| `string/which.rs` | Which of a few texts a string is, for `switch`. |
| `table.rs` | What a `Map` is made of: entries in the order added, and where each key is. |
| `v8_math/` | V8's math functions, ported so that `sin`, `log` and the like match Node bit for bit. |
| `walk.rs` | Going through the entries of a `Map` in order. |

## `crates/rt-web/src`: browser runtime copied into generated crates

| Where | What |
|---|---|
| `web/` | The browser runtime: DOM elements, listeners, and what happens to them when the program stops. Files: `attributes`, `calls`, `classes`, `document`, `element`, `events`, `focus`, `inputs`, `pending`, `query`, `relations`, `shim`, `style`, `text`, `timers`, `tree` |

## `crates/rt-js/src`: what passes to JavaScript, copied into crates that need it

| Where | What |
|---|---|
| `js/` | Strings and arrays to and from JavaScript, for exports, the page and `localeCompare`. Files: `arrays`, `items`, `strings` |

## `crates/rt-console/src`: `console`, copied into crates that print

| Where | What |
|---|---|
| `console/` | Copies values into JavaScript values and prints them. Files: `call`, `collections`, `copier`, `method`, `objects`, `shim`, `values` |

## Tests

| Where | What |
|---|---|
| `crates/{frontend,checker}/tests/errors/` | rejected programs and their messages, by topic |
| `crates/codegen/tests/snapshots.rs` | generated Rust compared with `tests/snapshots/` |
| `crates/cli/tests/run/` | end to end: Wasm against plain JS, pages, the server |
| `crates/rt-core/src/tests/` | the runtime library, natively |
| `tests/run/`, `tests/dom/` | the programs and JS that the end-to-end tests run |
| `tools/fuzz/` | random programs checked against JavaScript, see its README |

## Notes

| Where | What |
|---|---|
| `docs/` | the plan and decisions (`BRIEF`), the state of the work (`STATUS`), this file |
| `.claude/memory/` | Claude Code's notes on the project, imported by `CLAUDE.md` |
| `.claude/commands/` | `/setup-memory`, run once on each machine |
