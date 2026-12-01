---
description: Save the notes on this project in the repository (once on each machine)
disable-model-invocation: true
---

Make Claude Code keep this project's memory in `.claude/memory/` of this clone.

1. Find the absolute path of the repository root:
   `git rev-parse --show-toplevel`.
2. In `.claude/settings.local.json` under that root, set `autoMemoryDirectory` to
   `<root>/.claude/memory`. Create the file if it is missing, and keep every other
   setting in it. Never write the path into a file that git tracks.
3. Check that the file is valid JSON and that `git check-ignore` lists it.
4. Say which path is set now, and that it applies once `claude` is restarted.
