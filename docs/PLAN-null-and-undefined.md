# Plan: `T | null | undefined` (waiting for the author's OK)

Written 2026-12-03, after M112. Nothing in this file is built yet.

## What the author would gain

Everyday TypeScript has values that may be `null`, may be `undefined`, or both:

```ts
function label(name: string | null | undefined): string { return name ?? "none"; }
interface User { nickname?: string | null; }   // optional AND nullable
const found: string | null | undefined = map.get(key) ?? maybeNull;
```

Today each of these is an error: `a type cannot be both `| null` and `| undefined` yet`
and ```?` together with `| null` is not supported yet``. They come up with JSON from APIs
(`null` for "empty", a missing key for "not sent"), with optional parameters that callers
pass `null` to, and with DOM code (`el.value ?? null`).

## What JS does (the rule from `follow-js-ts-behavior`)

- `null` and `undefined` are two values. `null === undefined` is `false`, `null == undefined`
  is `true`.
- `x ?? d` replaces both. `x?.y` stops at both. `typeof null` is `"object"`, `typeof
  undefined` is `"undefined"`.
- `console.log` and `JSON.stringify` tell them apart (`JSON.stringify` of an object leaves
  out an `undefined` property and keeps a `null` one).
- A check `x === null` narrows to what is not `null` and may still be `undefined`.

## How tsrs models it today

`Type::Nullable(inner, Nothing)` where `Nothing` is `Null` or `Undefined`: one "nothing" per
type, `Option<T>` in Rust. The narrowing code (`narrow/kinds.rs`) has `Kind::Null` and says in
a comment that it "stands for `undefined` too: a type has only one of them". Counts of the
places that mention these (from `grep`, 2026-12-03):

| crate | `Nullable` | `Nothing` | `Kind::Null` |
|---|---|---|---|
| frontend | 13 | 22 | 7 |
| checker | 110 | 65 | 21 |
| codegen | 41 | 10 | 7 |

Objects already have a hidden second layer: a plain interface's optional property
`x?: T | undefined` is stored as `Option<Option<T>>` so `console.log` can tell an absent
property from one holding `undefined` (`objects/declaration.rs`).

## The design I would build

**One new value of `Nothing`: `Both`.** `string | null | undefined` is
`Nullable(String, Both)`. It is not a nested `Nullable`: one type with three states, which
keeps every `match` on `Nullable(inner, _)` meaning what it means now.

**Rust form: `Option<Option<T>>`**, outer `None` is `undefined`, `Some(None)` is `null`,
`Some(Some(v))` is the value. This is what objects already use for optional properties, so
the printing code, the `Drop` and trace code and the JSON copier already know it. Not chosen:
a new `enum Maybe<T> { Value, Null, Undefined }` in the runtime (clearer, but a second
representation for the same idea, and every runtime helper would need both).

**Narrowing: split `Kind::Null` into `Kind::Null` and `Kind::Undefined`.**
- `kinds_of(Nullable(T, Null))` = kinds of `T` plus `Null`; `(T, Undefined)` plus
  `Undefined`; `(T, Both)` plus both.
- `x === null` removes or keeps only `Null`; `x === undefined` the same for `Undefined`;
  `x == null` and `x != null` (loose equality with the literal, which tsrs does not allow
  today) would act on both, so I would add exactly that one loose form, since it is how most
  TS writes "is nothing".
- `narrowed_type` recomputes the type from the kinds left: `Both` minus `Null` is
  `(T, Undefined)`, minus both is `T`. This replaces the one-line comment above.
- The facts are per variable, so nothing about how facts combine at `if`/`else` joins changes.

**Conversions** (`conversions/nullable.rs`, `convert.rs`, `coalesce.rs`):
- a `T` wraps to `Some(Some(v))`; `null` to `Some(None)`; `undefined` to `None`;
- `T | null` and `T | undefined` both widen to `Both` (one extra `Some(..)` or a re-map);
- `??` and `?.` treat both states as nothing; `x!` stops on either.

**Where `?` and `| null` meet:** `x?: string | null` becomes `Nullable(String, Both)`; the
"second layer" for plain objects stays as it is for `x?: string`.

**The edges:**
- `console.log` and `JSON.stringify`: `OrUndefined`/`Option` already print the right word per
  layer; `Both` prints the layer that is there.
- `JSON.parse`: a `Both` field accepts a missing key (`undefined`), `null` and a value.
- Export boundary: an argument or result of this type crosses as `T | null | undefined`
  (the generated wrapper today takes `null` and `undefined` apart for each).
- Map values and array items that are `Both` stay refused (as `T | undefined` is today):
  "collections that hold `undefined`" is a separate, later step.

## Order of work (TDD, one commit)

1. Error tests that change meaning: the two messages above become accepted programs;
   `x === undefined` on a `T | null` stays an error as it is now.
2. Checker tests for every operation on a `Both`: narrow by each check, `??`, `?.`, `!`,
   assignments of `null`, `undefined` and a value, passing to a `T | null` parameter (an
   error, since `undefined` may be in it), returning, comparison `=== null`.
3. `Kind::Undefined`, `Nothing::Both`, `kinds_of`, `narrowed_type`.
4. Conversions and comparisons in the checker.
5. Codegen: type text, wrap/unwrap/coalesce/is-null, console and JSON, export wrapper.
6. Run tests against Node: every state through each operation (`tests/run/nothing_both.ts`).
7. Fuzz (the checker's rules change): `tools/fuzz/README.md`.

## Risks, and how I would check them

- **The 110 `Nullable` places** are mostly `Nullable(inner, _)` matches that do not care which
  nothing it is; `Both` would pass through them unchanged. The ones that do care (conversion,
  comparison, narrowing, codegen of wrap/unwrap) are about 25. I would list them with `grep`
  first and tick each off in the commit message.
- **`rustc` rejecting what the checker accepted** is the invariant to protect (CLAUDE.md): the
  run tests build every case, and the fuzz tests find the combinations I did not think of.
- **Speed:** `Option<Option<T>>` of a pointer type is two words where `Option<T>` was one.
  Only values written `| null | undefined` pay for it.

## Alternatives, and why not

- **Treat the two as one nothing** (both mean `None`). Smallest change, but `x === undefined`
  would be true for a `null`, which JS says is false, and `console.log` could not print the
  right word. It would break the rule "follow JS/TS first". Rejected in M108.
- **A real `Nullable(Nullable(T, Null), Undefined)`.** Same Rust, but every `match` on
  `Nullable(inner, _)` would then see another `Nullable` as `inner` and have to be audited;
  `Both` avoids that.
- **Leave it refused.** Cheapest. The cost is that any program that touches an API whose
  fields may be missing or `null` needs to be rewritten by hand to `T | null`, and
  `JSON.parse` of such data cannot be typed.

## What I need from the author

One word: **go** (build it as above), **no** (leave it refused; I pick another item from
`docs/STATUS.md`), or a change to the design (for example: refuse the loose `== null`, or use
the `enum Maybe<T>` form).
