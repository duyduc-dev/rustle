---
name: handover
description: "Where the work stood on 2026-12-01, the recommended next step and the open questions"
metadata:
  type: project
---

State on 2026-12-01: milestones M1 to M42 are done. All checks were clean after
M42 on Linux (WSL).

**Recommended next:** number arrays across the export boundary, with a demo that
measures the speed against plain JavaScript.

**Why this one:** speed in the browser is the user's first target (see
[[history]]), and so far an export cannot take an array.

**How to apply:** it needs the user's choice first, since the arrays would be
copied. Offered to the user as "demo", not started.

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
