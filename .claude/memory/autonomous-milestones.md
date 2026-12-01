---
name: autonomous-milestones
description: "User asked on 2026-12-01 for tsrs work to continue autonomously (pick the recommended item, implement, repeat) until they say stop"
metadata:
  type: feedback
---

On 2026-12-01 the user said: "after all you just auto pick a point recommended to
do it until no thing, then you can suggest new thing and auto implement unti I
let you stop".

So: take the recommended next item and implement it without waiting for OK; when
the list is empty, propose new items and implement those too; keep going until the
user says stop.

**Why:** they want progress without approving every milestone.

**How to apply:** this replaces "plan, then wait for OK" in
[[tsrs-working-agreement]] until they say stop. The rest still holds: one
milestone at a time with tests, docs, commit and push, and an honest report after
each; design choices go in the decisions table with the option picked; a choice
that changes what the language means is still worth asking about (as with optional
properties, M38); the native and server phase stays off until they ask for it by
name; [[commits-no-ai-author-no-email]].
