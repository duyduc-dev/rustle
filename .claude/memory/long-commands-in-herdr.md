---
name: long-commands-in-herdr
description: "Run long shell commands in the background, in the Herdr tab named shells when inside Herdr"
metadata:
  node_type: memory
  type: feedback
  originSessionId: ca0ac9f4-e4f4-46c3-8be8-e4d819d15f78
  modified: 2026-12-01T04:07:53.113Z
---

On 2026-12-01 the user asked that shell commands, one or several, run in the
background, and that they go in the Herdr "shells" tab.

**Why:** they want to watch what runs without it holding up the conversation.

**How to apply:** for builds, tests, servers and other long commands. Only when
`HERDR_ENV=1`; load the `herdr` skill first. Look the tab up by its label with
`herdr tab list`, make sure its pane is at an idle prompt, use `herdr pane run`,
and wait with `herdr pane wait-output` as a background task. For more than one at
a time, split that tab or add tabs without taking focus. Leave other tabs and
agents alone. Outside Herdr, use ordinary background tasks. Short checks can run
directly.
