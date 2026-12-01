---
name: handover
description: "Where the work stood on 2026-12-01, the recommended next step and the open questions"
metadata:
  type: project
---

State on 2026-12-01: milestones M1 to M40 are done. Fast tests, format, clippy
and `tsc` were clean after M40 on Linux (WSL); the server end-to-end test is
unreliable there (failed in 3 of 3 full runs and 1 of 16 runs alone).

**Recommended next:** find why `serve_rebuilds_and_reloads_the_page` fails,
mostly among the other tests (it gives up waiting). Start in `tests/dom/serve.mjs` and
`tests/dom/chrome.mjs`.

**Why this one:** each milestone ends with a full run, which should be clean.

**How to apply:** on "continue" or "ok", do it, following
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
