---
name: follow-js-ts-behavior
description: A new feature starts from what JavaScript and TypeScript normally do; deviate only when Rust forces it, and say so
metadata:
  type: feedback
---

On 2026-12-02, while number keys for `Record` were being added, the user said: "when
you implement new feature, you should base on normal behavior of js/ts first".

**Why:** tsrs promises that the Wasm behaves like the JavaScript it came from, and that
the same file is valid TypeScript. A rule that is stricter or different from JS/TS
surprises a TypeScript developer, so it needs a reason.

**How to apply:** before designing, write down what JS does at run time and what `tsc`
accepts and infers (index with a number on `Record<string, V>`, `in` with a number, key
order, `-0`, `NaN`). Make the tests compare with Node first. Where tsrs must differ (for
example `r[k]` is a `V | undefined`, because JS gives `undefined` for a missing key and a
Rust `V` cannot hold it), keep it small, record it in the decisions table with the
alternative that was not chosen, and say it plainly in the README. See
[[tsrs-working-agreement]] and [[working-lessons]].
