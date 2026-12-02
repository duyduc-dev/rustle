---
name: working-lessons
description: "Mistakes made while building tsrs and how to avoid them: tests, shell commands, random tests"
metadata:
  type: feedback
---

- **Check a test name is unused before creating it** (`ls tests/run`). In M38 a
  new `optional.ts` overwrote the M19 test.
- **Check exit codes, not only filtered output.** The same mistake broke the test
  build, and a `grep` hid it. `cargo test` also stops at the first failing test
  program, so the ones after it have not run.
- **Do not `rm -rf` a path held in a shell variable.** A built-in safety check
  denies it and only the user may approve it. Make fresh folders with `mkdir -p`
  or `mktemp -d` instead.
- macOS `sed` has no `\b`: use `python3 -I` for edits that need it. After
  `cargo fmt` reflows code, a script of exact replacements can fail halfway, with
  the earlier ones applied: redo only the rest.
- `oxc` rejects some mistakes itself (`a?: i32 = 1`, a required parameter after an
  optional one), with its own message.

- **Measure the parts before naming a cause of slowness.** In M43 "the copy" and
  a slow loop over a top-level array were two different problems, and each guess
  made before measuring each part was wrong in some way.

**Why:** each of these cost time once.

**How to apply:** while adding tests and running checks. Random tests have found
real bugs that the written tests missed (M31 events, M34 `entries()`), so run the
ones in `tools/fuzz/README.md` after changing rules, and break a new rule on
purpose once to see that a test notices.

- **Read the `ok`/`FAIL` lines of the check round before committing.** In M65 the
  `FAIL unit` line was in the output and the commit was pushed anyway; two
  follow-up commits fixed an outdated snapshot and two error tests that named
  `Math` members that had just been added. Gate the push on all lines being `ok`.

- **TDD: the test comes first.** In M68 the code was written before its tests and
  the author asked for TDD. Write the error test or snapshot, run it, see it fail
  for the right reason, then write the code. A test that was never red proves
  nothing.
