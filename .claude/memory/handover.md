---
name: handover
description: "Where the work stood on 2026-12-01, the recommended next step and the open questions"
metadata:
  type: project
---

State on 2026-12-01: milestones M1 to M40 are done. All checks were clean after
M40 on Linux (WSL), including 3 full end-to-end runs once the server test was
given more time.

**Recommended next:** programs of more than one file, with `import` between them.
Today a program is one file. Proposed to the user, not started. It involves
choices (which forms of `import`, how names are resolved), so give a short plan
first.

**Why this one:** both of the user's targets need it (see [[history]]), and the
server phase still waits for them to start it.

**How to apply:** on "continue" or "ok", give that plan, following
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
