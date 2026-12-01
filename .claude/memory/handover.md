---
name: handover
description: "Where the work stood on 2026-12-01, the recommended next step and the open questions"
metadata:
  type: project
---

State on 2026-12-01: milestones M1 to M46 are done. All checks were clean after
M46 on macOS (Apple silicon).

**Recommended next:** M47, `export const` arrow functions in the built file, such
as `export const double = (n: number): number => n * 2;`.

**Why this one:** the user chose it as "B", to come after the loop counters (M46),
and it is a common way to write TypeScript.

**How to apply:** do it on "continue", following [[autonomous-milestones]].
Explain it with an example when proposing it (see [[history]]).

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
