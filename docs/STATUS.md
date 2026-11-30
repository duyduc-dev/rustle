# Status and handover

Last updated 2026-11-30.

## Where the work stands

| Milestone | State |
|---|---|
| M1 hello Wasm | done |
| M2 functions end to end | done |
| M3 type checker, `i32` | done |
| M4 data: strings, arrays, objects, classes, `T \| null` | done |
| M5 closures, array methods, unions, `switch` | done |
| M6 browser and DOM runtime | done |
| M7 developer experience | done |
| M8 forms and lists: more of the DOM (added after the brief) | done |
| Native and server phase | not to be started until the author says so |

At the end of M8 all fast and end-to-end tests (including the ones in headless
Chrome), `cargo fmt`, `clippy` and `tsc` were clean.

## Next step: refactoring

The author asked for it on 2026-11-30. The plan below is **proposed, not approved
or started**.

Pure refactoring: no new features and no change in behaviour. The proof is that
the generated Rust and the error messages stay identical, for the examples, the
tests and many random programs.

1. Split the three largest files into modules by topic: `codegen/src/lib.rs`
   (1844 lines), `frontend/src/lower.rs` (1708) and `checker/src/expressions.rs`
   (1554).
2. Break up the eight functions longer than 100 lines that are not tests (the
   longest, code generation of an expression, is 239), mostly as one method for
   each kind of node.
3. Replace the 15 `uses_*` flags in the code generator with one set of what the
   file needs.
4. Move the Rust text of the generated helper functions into its own file.

Left out unless asked for:

- one shared way to walk the syntax trees. About a dozen functions walk them on
  their own, and some have catch-all arms, so a new kind of node can be missed.
  This is the most useful change for safety and also the riskiest;
- sharing the string conversion that the generated code and `rt-web` each have
  (this changes the generated Rust).

## After the refactoring

Nothing is decided. Candidates, with the first one recommended:

1. everyday language features: `console.log`, `Math.*`, `? :`, more string and
   array methods, `parseFloat`;
2. the memory leaks from cycles, above all listeners that hold elements;
3. speed: copying strings to and from the page, formatting numbers, linked lists,
   creating closures;
4. more of the DOM: inputs from the page's own HTML (`instanceof`), `submit`,
   `style`, `querySelector`, timers;
5. the native and server phase, only when the author asks for it.

## Known limits and rough edges

The full list per feature is in the [README](../README.md). The ones most likely
to surprise:

- `Result`, `Option`, `Str`, `Rc` and other names the generated Rust uses cannot
  be type names.
- A type name starting with a lowercase letter compiles, but `rustc` prints a
  `non_camel_case_types` warning.
- Classes cannot be union members, union values cannot be compared with `===`, and
  `switch` works only on `variable.kind`.
- Objects and functions that refer to each other in a cycle are never freed.
- Exports pass only numbers, booleans and strings. There are no module-level
  variables, `Math.*` or `console.log`.
- The page support is partial: no `querySelector`, parents or children, `submit`,
  timers or `style`; inputs only from `createElement("input")`; only `keydown`
  receives an event, with `key`.
- A listener that holds an element of its own part of the page keeps that part
  alive, also after removal. Holding an `id` instead avoids it, except for an
  input that reads its own value.
- DOM-heavy code is slower than plain JS (see [DOM](../README.md#dom)).
- `wasm-bindgen` 0.2.130 lets one old listener run on a replaced instance. tsrs
  guards against it in `rt-web`. Check again when upgrading; the author may want
  to report it upstream.
- Creating closures, walking linked lists and formatting numbers are much slower
  than plain JS (see [Performance](../README.md#performance)).
- `tsrs watch` follows one file. A quick build is not a debug build: there are no
  Wasm source maps or debugger support.
- `__div` can be removed once `rustc` ships an LLVM with issue 246503 fixed.

## An untracked file that disappeared

`examples/hello.ts`, written by the author and never committed, was no longer in
the folder on 2026-11-30. Reconstructed from the Rust that was generated from it
(`greet` may have used `+` instead of a template literal):

```ts
export function greet(name: string): string {
  return `Hello, ${name}!`;
}

export function sum(n: i32): number {
  let total: number = 0;
  for (let i: i32 = 1; i <= n; i++) {
    total += i;
  }
  return total;
}
```

## Set up another machine

Developed on macOS (Apple silicon) with rustc and cargo 1.100.0, wasm-pack
0.15.1, Node 26.13.1, Python 3.9 and Google Chrome (`cargo test -- --ignored`
needs it; set `CHROME` if it is elsewhere). Crate versions are pinned in
`Cargo.toml` and `Cargo.lock`.

1. Clone. The remote uses `duyduc-dev.github.com`, an SSH host name of your own,
   so the new machine first needs it in `~/.ssh/config`:

   ```
   Host duyduc-dev.github.com
     HostName github.com
     User git
     IdentityFile ~/.ssh/<the key for that account>
     IdentitiesOnly yes
   ```

   ```sh
   git clone duyduc-dev.github.com:duyduc-dev/rustle.git
   ```

2. Keep email addresses out of commits. Git settings are not cloned, so run this
   in the new clone:

   ```sh
   git config user.name "<your name>"
   git config user.email ""
   ```

3. Install the tools (see the [README](../README.md#one-time-setup)), then check:

   ```sh
   rustup target add wasm32-unknown-unknown
   brew install wasm-pack
   cargo test
   cargo test -- --ignored
   ```

`target/` and `build/` are not committed and are recreated by those commands.
Claude Code's saved memory and chat history stay on the old machine;
[CLAUDE.md](../CLAUDE.md) and this file carry what is needed.

## Checks before closing a milestone

1. `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings`, `cargo test`,
   `cargo test -- --ignored`, and `tsc`.
2. Snapshots of earlier examples change only when intended.
3. The [random-program tests](../tools/fuzz/README.md) for what changed. Break the
   new rule on purpose once, to see that a test notices.
4. A new example in headless Chrome (`tools/fuzz/page_check.mjs`, or `tests/dom`
   for pages that use the DOM).
5. `node bench/bench.mjs` (and `bench/dom.mjs`) if speed could have changed;
   report slowdowns.
6. Update the README, the decisions table and this file, then commit and push.
