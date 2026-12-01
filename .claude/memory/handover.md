---
name: handover
description: "Where the work stood on 2026-12-01, the recommended next step and the open questions"
metadata:
  type: project
---

State on 2026-12-01: milestones M1 to M43 are done. All checks were clean after
M43 on Linux (WSL).

**Recommended next:** make arrays cross between JavaScript and Wasm faster,
starting with string arrays.

**Why this one:** speed in the browser is the user's first target (see
[[history]]), and M43 measured passing arrays as usually slower than plain
JavaScript, strings by far the most.

**How to apply:** proposed to the user, not started. Measure with
`bench/exports.mjs` before and after. Details in `docs/STATUS.md`.

Open questions that need the user:

- Objects across the export boundary: arrays cross since M43, as copies written
  back. Objects would need more, since they can refer to each other.
- Whether to support `readonly number[]` in source, which TypeScript developers
  write for arrays a function does not change.
- Whether `null` for a plain parameter with a default value (`a: number = 5`)
  should stop, as it does for the types of M40. Today it gets the default.
- `try`/`catch`: changes how all generated code looks. Recommended to wait.
- `async` and `fetch`: need a design of their own.
- The native and server phase: only when the user asks for it.

Other candidates, and the known limits, are in `docs/STATUS.md`. Decisions made
so far are in the table in `docs/BRIEF.md`.
