---
name: handover
description: "Where the work stood on 2026-12-01, the recommended next step and the open questions"
metadata:
  type: project
---

State on 2026-12-01: milestones M1 to M45 are done. All checks were clean after
M45 on Linux (WSL).

**Recommended next:** make loop counters written `let i = 0` as fast as
`let i: i32 = 0`, without changing what they do.

**Why this one:** M45 gives such a counter the type `number` (the user's choice),
and a loop over an array with it measured about 4 times slower. Speed in the
browser is the user's first target (see [[history]]).

**How to apply:** offered to the user after M45, not started. Details in
`docs/STATUS.md`. The user's choice B, `export const` arrow functions, comes
after.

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
