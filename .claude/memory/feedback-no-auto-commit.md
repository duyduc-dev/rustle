---
name: feedback-no-auto-commit
description: Do not commit or push until the author asks, for now (overrides the one-commit-per-milestone rule)
metadata:
  type: feedback
---

On 2026-12-05 the author said: "please don't auto commit at currently until I ask".

**Why:** they want to review changes before they go into history.

**How to apply:** finish the work and the checks, leave the changes in the working tree, and say what is uncommitted. Commit and push only when they ask. This replaces the "commit and push after each milestone" step in [[autonomous-milestones]] until they say otherwise.
