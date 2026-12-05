---
name: project-source-target
description: A target of the project (stated 2026-12-05) - compile a whole source tree of vanilla JS or TS, not only one file
metadata:
  type: project
---

On 2026-12-05 the author said: "you should note that target in the feature that we
will compile it from a source not only 1 file, like a source code of vanilla js or ts".

So the goal is to compile a **project**: a folder of source files (TypeScript, and also
plain JavaScript), the way a vanilla JS or TS web app is laid out, and not one `.ts`
file at a time.

**What exists today:** `tsrs build file.ts` takes one entry file and follows its `import`
statements (M41, `frontend/src/modules/`), joining the files into one program. There is no
project input (a folder, a `tsconfig.json`, several entry points, an HTML page that names
its scripts) and no `.js` input.

**What would be needed (not designed, not started):**
- Input: an entry file or a folder, `tsconfig.json` (`include`, `paths`), more than one
  export surface, and the page that loads the code.
- Plain JavaScript has no types, and tsrs is statically typed with no `any`. A design
  choice is needed first: types from JSDoc or `// @ts-check`, types inferred from use,
  or a required migration to annotated TS. This conflicts with "no `any`" in the brief,
  so say so when it is designed.
- Packages from `node_modules` are out of reach until the language covers what they use.

**Why:** the point of the project is to take the code of a real web app (phase 1, the
browser) and run it faster as Wasm, and real apps are many files.

**How to apply:** treat it as a milestone to plan, with a design choice to record in the
decisions table of `docs/BRIEF.md`, once the author says continue (the run is paused after
M224). Do not start the native or server phase for it. See [[autonomous-milestones]] and
[[handover]].
