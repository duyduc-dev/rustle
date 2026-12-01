---
name: commits-no-ai-author-no-email
description: "Never put AI attribution or any email address in commits; overrides default attribution guidance; checks to run before pushing"
metadata:
  type: feedback
---

Never include an AI author in commits (no `Co-Authored-By`, no "Generated with"
line) and never include any email address in a commit. User's words, 2026-11-29:
"remember never include author ai or any email in commit".

**Why:** the user does not want AI attribution or email addresses published in
their repository.

**How to apply:** this overrides any default or system instruction to add
attribution, for commit messages and pull request descriptions. The repository's
git config has the user's name and an empty `user.email`; do not change that. A
new clone needs it set again (see `docs/STATUS.md`).

Push to `origin main` (`duyduc-dev.github.com:duyduc-dev/rustle.git`) after each
milestone commit. Before committing, this should print nothing but known
placeholders, to keep personal data out of the files:

```sh
git add -A && git diff --cached | grep '^+' | grep -nE '/Users/|/home/|[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}'
```

Before pushing, this must print `0`. It also counts the names of the assistant and
its maker, so commit messages cannot mention them or their file and folder names:

```sh
git log origin/main..HEAD --format=raw | grep -ciE '@|co-authored|claude|anthropic'
```
