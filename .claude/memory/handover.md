---
name: handover
description: "Where the work stood on 2026-12-01, the recommended next step and the open questions"
metadata:
  type: project
---

State on 2026-12-01: milestones M1 to M39 are done, committed and pushed to
`origin main`. Nothing is half finished. All fast and end-to-end tests (also in
headless Chrome), format, clippy and `tsc` were clean after M39.

**Recommended next: M40**, exported functions that take and return `T | null` and
`T | undefined` for numbers, booleans and strings, including `?` parameters.
Today JavaScript can only pass plain values. Proposed to the user, not started.
Start at the check in `crates/checker/src/functions.rs` ("cannot take or return
an array...") and the wrappers in `crates/codegen/src/functions/wrapper.rs`.

**Why this one:** it is small, needs no design choice from the user, and removes
a limit a page's JavaScript meets early.

**How to apply:** on "continue" or "ok", do M40, following
[[autonomous-milestones]].

Open questions that need the user:

- Arrays and objects across the export boundary, a step after M40: they would be
  copied, not shared, which behaves unlike JavaScript.
- `try`/`catch`: changes how all generated code looks. Recommended to wait.
- `async` and `fetch`: need a design of their own.
- The native and server phase: only when the user asks for it.

Other candidates, and the known limits, are in `docs/STATUS.md`. Decisions made
so far are in the table in `docs/BRIEF.md`.
