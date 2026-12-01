---
name: handover
description: "Where the work stood on 2026-12-01, the recommended next step and the open questions"
metadata:
  type: project
---

State on 2026-12-01: milestones M1 to M41 are done. All checks were clean after
M41 on Linux (WSL).

**Recommended next:** M42, let two files declare the same name at the top level,
as TypeScript does. Proposed to the user, not started.

**Why this one:** in M41 the user chose an error for now, with this to follow
(see [[history]]). It is a limit that real programs will meet.

**How to apply:** names must differ in the generated Rust, while what
`console.log` prints and error messages keep the name written. Follow
[[autonomous-milestones]].

Open questions that need the user:

- Arrays and objects across the export boundary: they would be
  copied, not shared, which behaves unlike JavaScript.
- Whether `null` for a plain parameter with a default value (`a: number = 5`)
  should stop, as it does for the types of M40. Today it gets the default.
- `try`/`catch`: changes how all generated code looks. Recommended to wait.
- `async` and `fetch`: need a design of their own.
- The native and server phase: only when the user asks for it.

Other candidates, and the known limits, are in `docs/STATUS.md`. Decisions made
so far are in the table in `docs/BRIEF.md`.
