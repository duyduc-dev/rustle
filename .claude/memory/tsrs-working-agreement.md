---
name: tsrs-working-agreement
description: "How the user wants to work on tsrs (milestones, summaries, tests, honesty)"
metadata:
  type: feedback
---

Project: a TypeScript-like language compiled to Rust, then Wasm (browser first)
and later native. Name `tsrs`, repository `rustle`.

Rules the user gave (2026-11-29):

- Work in small milestones.
- Before a milestone, give a 5-10 line plan and wait for OK if it involves a
  design choice. [[autonomous-milestones]] replaces this until they say stop.
- After each milestone: what was built, how to run it, which Rust concepts
  appeared (with TS comparisons).
- Show generated Rust next to source in examples.
- Write tests as you go; commit once per milestone with a clear message.
- Say plainly when something is harder than expected or Wasm is not faster.
- Check current crate and tool versions before pinning, and report the choice.

**Why:** the user is learning Rust while building and wants to steer design
decisions. See [[user-ts-dev-rust-beginner]].

**How to apply:** at the start of every milestone and at its end. The checks that
close a milestone are listed in `docs/STATUS.md`.
