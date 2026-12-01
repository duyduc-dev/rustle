---
name: handover
description: "Where the work stood on 2026-12-01, the recommended next step and the open questions"
metadata:
  type: project
---

State on 2026-12-01: milestones M1 to M49 are done. All checks were clean after
M49 on macOS (Apple silicon).

**Recommended next:** M50, `static` methods and fields of classes.

**Why this one:** common TypeScript, no design choice, and Node can run it, so it
can be compared. (`enum` cannot: Node 26 refuses it.)

**How to apply:** offered after M49, with an example (see [[history]]); do it on
"ok" or "continue", following [[autonomous-milestones]].

Open questions that need the user:

- Objects across the export boundary: arrays cross since M43, as copies written
  back. Objects would need more, since they can refer to each other.
- Whether `null` for a plain parameter with a default value (`a: number = 5`)
  should stop, as it does for the types of M40. Today it gets the default.
- `try`/`catch`: changes how all generated code looks. Recommended to wait.
- `async` and `fetch`: need a design of their own.
- The native and server phase: only when the user asks for it.

Other candidates, and the known limits, are in `docs/STATUS.md`. Decisions made
so far are in the table in `docs/BRIEF.md`.
