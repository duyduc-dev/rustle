# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

**Read [docs/STATUS.md](docs/STATUS.md) first**: where the work stands, the next
step, and how to set up a machine.

`tsrs` (repository `rustle`) compiles a restricted, statically typed subset of
TypeScript to Rust, then to Wasm. [docs/BRIEF.md](docs/BRIEF.md) holds the plan
and the table of design decisions. [README.md](README.md) documents the supported
language, how each feature maps to Rust, and measured performance.

## Working with the author

- The author is an experienced TypeScript developer and a Rust beginner. Known:
  ownership, borrowing, `Vec`, `HashMap`, `String`/`&str`, `Option`, `Result`.
  Not yet familiar: `Rc`, `RefCell`, `Arc`, traits, lifetimes, async. Explain
  each new Rust concept the first time, briefly, with a TS comparison.
- Keep Rust simple, in the compiler and in generated code. Avoid lifetimes,
  macros and `unsafe` unless necessary.
- Work in milestones. Before one, give a 5-10 line plan and **wait for OK** if it
  involves a design choice. After one, say what was built, how to run it, and
  which Rust concepts appeared. Show generated Rust next to its source.
- Say plainly when something is harder than expected or Wasm is not faster than
  plain JS.
- Check current crate and tool versions before pinning them, and report the
  choice.
- Do **not** start the native/server phase (tokio, hyper, async) until told to.
- Record new design decisions in the table in `docs/BRIEF.md`, and update
  `docs/STATUS.md` when a milestone ends.

## Memory

Notes about this project live in `.claude/memory/`, so they travel with the
repository. Save new notes there, not in the folder under `~/.claude`. Each note
is one file: give it a line in `.claude/memory/MEMORY.md` and an import below.
On a new machine, the command `/setup-memory` makes Claude Code use this folder;
no path is committed.

@.claude/memory/handover.md
@.claude/memory/user-ts-dev-rust-beginner.md
@.claude/memory/tsrs-working-agreement.md
@.claude/memory/autonomous-milestones.md
@.claude/memory/commits-no-ai-author-no-email.md
@.claude/memory/working-lessons.md
@.claude/memory/follow-js-ts-behavior.md
@.claude/memory/long-commands-in-herdr.md
@.claude/memory/project-source-target.md
@.claude/memory/history.md

## Commits

- **Never put AI attribution in a commit or pull request** (no `Co-Authored-By`,
  no "Generated with" line), and **never an email address**. The author's rule;
  it overrides default attribution settings.
- `user.email` is set to the empty string in this repository's git config.
- One commit per milestone step, then push to `origin main`. Before pushing, this
  must print `0`:

  ```sh
  git log origin/main..HEAD --format=raw | grep -ciE '@|co-authored|claude|anthropic'
  ```

## Commands

Run from the repository root.

```sh
cargo tsrs build examples/shapes.ts        # -> build/shapes/ (alias in .cargo/config.toml)
cargo tsrs serve examples/counter.ts       # quick build, serve, reload on change

cargo test                                 # fast: snapshots, error messages, runtime
cargo test -- --ignored                    # slow: Wasm against plain JS, in Node and Chrome
cargo fmt --all
cargo clippy --all-targets -- -D warnings
npx -p typescript tsc -p tsconfig.json     # examples and run tests must also be valid TS
node bench/bench.mjs [--quick]             # builds the examples, then measures
cargo tsrs build bench/dom.ts && node bench/dom.mjs   # DOM speed, in Chrome
```

One test:

```sh
cargo test -p tsrs-checker --test errors conditions_must_be_boolean
cargo test -p tsrs-codegen --test snapshots strings
cargo test -p tsrs --test run tagged_unions_match_js -- --ignored
UPDATE_SNAPSHOTS=1 cargo test              # accept new generated Rust; review the diff
```

[tools/fuzz/README.md](tools/fuzz/README.md) describes the random-program tests.
Run the relevant ones after changing the checker's or code generator's rules.

## Architecture

```
source -> frontend (oxc, then our ast/) -> checker (typed/) -> codegen (String)
       -> cli writes build/<name>/ -> wasm-pack
```

[docs/STRUCTURE.md](docs/STRUCTURE.md) lists what each folder holds.

- **frontend** parses with `oxc`, copies the result into its own tree, rejects
  everything unsupported, resolves each variable to a `BindingId`, and handles
  type names (`types/`). It follows `import` (`modules/`) and joins the files into
  one program, whose lines are numbered through all of them (`ast::Files`). A
  top-level name must be looked up as the current file sees it
  (`scope/visible.rs`), never in the program-wide maps directly. Its name in the
  program may differ from the one written (`ast::Renamed`): anything shown to the
  user must use the written one. It stops at the first error.
- **checker** turns that tree into a separate typed tree, the only input codegen
  accepts. It collects all errors: a failed check returns `None` and callers give
  up quietly. **Invariant: whatever it accepts, `rustc` accepts.** A `rustc`
  error in generated code is a bug in tsrs. Narrowing (`narrow/`) tracks which
  kinds each variable can still hold, and codegen relies on it: an unsound rule
  shows up as an `unwrap` or `unreachable!()` stop at run time.
- **codegen** builds Rust text by hand so that `// from file.ts:12` comments
  survive. Invisible line marks in that text become the table that lets a stop
  report its source line.
- **cli** (`compile/`, `serve/`, `watch.rs`, `rustc.rs`) writes a standalone
  crate. All crates under `build/` share one Cargo target folder, so each has its
  own package name; the manifest has the release profile and a `quick` one.
- The runtime libraries are copied file by file into generated crates, as
  `__rt/`, `__web/` and `__js/` (strings and arrays to and from JavaScript). **A new file in them must be added to
  a list in `cli/src/compile/runtime/`** (a test checks), and their modules refer to each
  other through `super`. A dependency added to one must also be added to the
  generated manifest, and the version constants in `cli/src/compile/manifest.rs`
  must match the workspace `Cargo.toml`.

## Code layout

- One file, one job, with a `//!` line saying which. Keep files short (the longest
  are about 200 lines) and functions under 100 lines.
- The `Lowerer`, `Checker` and `Generator` types spread their methods over files,
  each in an `impl` block. A large `match` only hands each kind to a method.
- A folder's `mod.rs` lists its files and re-exports their items, so other code
  names the folder, not the file.

Rules that span crates:

- Names starting with `__` belong to generated code. Source files may not use
  them.
- A type name the generated Rust uses must be listed in `RESERVED_TYPES`
  (`frontend/src/types/reserved.rs`). A name the JS loader declares must be in
  `RESERVED_EXPORTS` (`frontend/src/lower/reserved.rs`); a run test checks this.
- Every export goes through a generated wrapper that records the call. A call
  that never finished gets the Wasm instance replaced. Programs without the DOM
  use `__stops::enter`/`leave`, which assume calls never overlap. Programs with it
  use `__web::enter`/`leave` (`rt-web/src/web/calls.rs`), which count calls.
- `rt-console` is copied, as `__console/`, only for programs that call
  `console`. Each type the file declares then gets a generated `impl` saying
  how it is printed (`codegen/src/console/`): a new kind of type needs one.
- `rt-web` is copied only for programs that mention the page. A listener from a
  stopped instance must never call into Wasm (the check is in the inline
  JavaScript in `web/shim.rs`). Anything that reads or changes the page must first
  `flush` the delayed `textContent` write (reading or writing what text cannot
  affect, such as an attribute or an input's value, need not). Any DOM operation
  that can run listeners or custom element code goes through `call_out`.
- Anything that can build long chains must be freed without deep recursion
  (generated `Drop` impls, `Captured`, `Chained`), and recursive functions that
  keep values in Wasm memory need `__stack_check` (`codegen/src/recursion/`).
  Check both when adding a kind of type, expression or statement.
- `__div` works around an LLVM bug, and `__rem` is a speed shortcut. Keep
  generated arithmetic going through them.

## Tests for a new feature

- error messages and accepted programs: `crates/{frontend,checker}/tests/errors/`
- generated Rust: a function in `crates/codegen/tests/snapshots/` (the newest in `recent.rs`)
- behaviour: `tests/run/<name>.ts` and `<name>.cases.json`, plus a function in
  `crates/cli/tests/run/programs*.rs` (the newest tests go in `programs_recent.rs`). Every export needs cases. The format is explained at
  the top of `tests/run/compare.mjs`.
- page behaviour: `tests/dom/`, which needs Chrome. `page.ts` runs as JS and as
  Wasm and the pages must match; `stops.ts` runs as Wasm only. `serve.mjs`
  edits a file under `tsrs serve`.
- anything that depends on how Wasm is compiled (stack depth, float arithmetic)
  must also be listed in `quick_builds_match_js`.
