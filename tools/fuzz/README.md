# Random-program tests

Scripts that write many random tsrs programs and check that the compiled Wasm
behaves like JavaScript. They are run by hand, not by `cargo test`. They need
Python 3, Node and wasm-pack.

`sh tools/fuzz/sweep.sh 1 2 3` runs the program generators and the narrowing
attacks below for each seed, and with `DOM=1` the page tests too. It runs four at
once and prints each as it finishes; `JOBS=2` runs fewer, to use less memory. To
run one by hand:

Set these up once, from the repository root. Work folders go outside the
repository.

```sh
cargo build -p tsrs
ROOT=$PWD
TSRS=$ROOT/target/debug/tsrs
FUZZ=$ROOT/tools/fuzz
WORK=$(mktemp -d)
```

Each number after a script name is a random seed: use several.

## Same results as JavaScript

| Script | Covers |
|---|---|
| `gen_basic.py` | numbers, `i32`, booleans, strings, calls, loops |
| `gen_arrays.py` | the above and arrays |
| `gen_objects.py` | the above, objects, classes and `T \| null` |
| `gen_closures.py` | closures, function values, array methods |

The first three also write a JS version that throws exactly where tsrs should
stop. Add `tame` as a third argument for small inputs, so that fewer calls stop.

```sh
cd "$WORK" && mkdir -p objects closures
python3 -I "$FUZZ/gen_objects.py" 1 objects
(cd objects && "$TSRS" build fuzz.ts) && node "$FUZZ/check_oracle.mjs" objects

python3 -I "$FUZZ/gen_closures.py" 1 closures
(cd closures && "$TSRS" build fuzz.ts) && node "$FUZZ/check_same.mjs" closures
```

`gen_features.py` mixes spread, optional properties, default values, `?.`,
destructuring, literal
texts, `switch` on strings and loops over strings and `entries()`, and is checked
like the closures.

`gen_math.py` mixes `? :`, `Math` and `**`, and is checked like the closures:

```sh
cd "$WORK" && mkdir -p math
python3 -I "$FUZZ/gen_math.py" 1 math
(cd math && "$TSRS" build fuzz.ts) && node "$FUZZ/check_same.mjs" math
```

## Unsound narrowing

These write small functions that use nullable and union values carelessly. The
checker rejects most. Every accepted one must run identically in JS and Wasm.

| Script | Attacks |
|---|---|
| `narrow_null.py` | null checks, loops and jumps |
| `narrow_closures.py` | the same with closures |
| `narrow_unions.py` | `typeof` on unions |
| `narrow_tagged.py` | `kind` checks and `switch` |

Add `undefined` as a last argument of `narrow_null.py` or `narrow_closures.py`
for the same programs with `undefined` in place of `null`.

```sh
cd "$WORK" && mkdir -p tagged
python3 -I "$FUZZ/narrow_tagged.py" 1 tagged "$TSRS" && node "$FUZZ/check_narrow.mjs" tagged
```

## The page

`gen_dom.py` changes a page in many orders through several handles to the same
elements, moves the focus about, and counts in what order listeners run. It runs
in headless Chrome as JS and as Wasm. The check gives the headless page the focus:
without that, no `focus` or `blur` listener runs at all.
A case that throws in JavaScript must stop in Wasm with the same reason, and the
cases after it run on a fresh page, since a stopped program starts with new
variables.

```sh
cd "$WORK" && mkdir -p dom
python3 -I "$FUZZ/gen_dom.py" 1 dom
(cd dom && "$TSRS" build fuzz.ts) && node "$FUZZ/check_dom.mjs" dom
```

## Damaged source

`mutate.py` damages a valid program many times. Each result must be rejected with
a source position or compile. `BUG` in its output means a crash or invalid Rust.

```sh
cd "$WORK" && mkdir -p mutated
# <program dir> <work dir> <tsrs> <count> <file name> <seed> [functions to keep]
python3 -I "$FUZZ/mutate.py" tagged mutated "$TSRS" 500 narrow.ts 1
```

## Other checks

```sh
# Number formatting and string operations on many random values
cd "$ROOT" && cargo tsrs build tests/run/strings.ts
node tools/fuzz/check_strings.mjs build/strings/pkg

# Random calls of every string method (the argument after the folder is a seed)
cargo tsrs build tests/run/string_methods.ts
node tools/fuzz/check_string_methods.mjs build/string_methods/pkg 1

# Random operations on a map, also while it is looped over
cargo tsrs build tests/run/maps.ts
node tools/fuzz/check_maps.mjs build/maps/pkg 1

# Random numbers through the bit operators
cargo tsrs build tests/run/operators.ts
node tools/fuzz/check_operators.mjs build/operators/pkg 1

# Random text and numbers through `Number`, `parseInt`, `toFixed` and the like
cargo tsrs build tests/run/numbers.ts
node tools/fuzz/check_numbers.mjs build/numbers/pkg 1

# Random calls of every function that uses the newer array methods
cargo tsrs build tests/run/array_methods.ts
node tools/fuzz/check_array_methods.mjs build/array_methods/pkg 1

# The case of every Unicode character. It reports the characters that Rust's
# newer Unicode knows and Node's does not: see the README.
node tools/fuzz/check_unicode.mjs build/string_methods/pkg

# A generated page in headless Chrome, while it is being served on port 8080
node tools/fuzz/page_check.mjs "$(mktemp -d)" http://127.0.0.1:8080 '{"totalArea": ["100", "3"]}'
```

## The engine's limit on nested calls (B3)

`stack_edge.ts` and `stack_edge.mjs` count the stops that lose their report just
short of the limit, for each `--stack-size`. Measured on 2026-12-02: with 350 KB or
less, 34 of 61 depths near the limit lose it (31 also lose the next call's); with
400 KB or more, almost none; from inside JavaScript that is itself nearly at its
limit, about 9 of 101 calls lose it at the default size. The cause is the call into
JavaScript, not the message (see the B3 row in `docs/STATUS.md`).
