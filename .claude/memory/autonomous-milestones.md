---
name: autonomous-milestones
description: "Standing instruction: pick the next item, decide design choices yourself, implement, test, push and repeat, until the user says stop; goal is phase 1, the browser"
metadata:
  type: feedback
---

On 2026-12-01 the user said: "after all you just auto pick a point recommended to
do it until no thing, then you can suggest new thing and auto implement unti I
let you stop".

On 2026-12-02 they widened it: "now just implement done, test done, you can auto
implement next suggestion without my ok or approve, you like a admin and can
decide by your self to achirve phase 1 run on wasm browser like memory I
mentioned", then "continue do that until I say stop", and "dont need to ask me
anything and waiting it, just decide your self as recommended".

So: finish a milestone (code, tests, docs, commit, push, short report), then start
the next one at once. Do not ask for approval, also for design choices, including
those that change what the language means: decide, record the choice and what was
not chosen in the decisions table, and say so in the report. Keep going until the
user says stop. The goal is phase 1: TypeScript compiled through Rust to Wasm
that runs faster in the browser (see [[history]]).

**Why:** they want progress without approving each step.

**How to apply:** this replaces "plan, then wait for OK" in
[[tsrs-working-agreement]]. The rest still holds: one milestone at a time with
tests, docs, commit and push, and an honest report; the native and server phase
(phase 2) stays off until they ask for it by name; actions that destroy work or
reach outside this repository still need them; [[commits-no-ai-author-no-email]].
