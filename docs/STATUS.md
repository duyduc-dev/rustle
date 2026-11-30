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
| M6 browser and DOM runtime | **planned, waiting for OK** |
| M7 developer experience | not started |
| Native and server phase | not to be started until the author says so |

At the end of M5 all fast and end-to-end tests passed, `cargo fmt`, `clippy` and
`tsc` were clean, and the shapes example gave the same results as Node in headless
Chrome.

## Next step: M6

Proposed on 2026-11-30. **Not approved or started.**

1. Add an `rt-web` crate built on `web-sys`, checking current versions before
   pinning.
2. Offer a small subset of the real DOM: `document.getElementById`,
   `createElement`, `appendChild`, `textContent` and click listeners.
3. Keep event handlers alive in Wasm, and replace the "call is running" flag in
   the generated `__stops.rs` with a counter, since handlers can overlap calls.
4. Queue text changes and apply them together after a handler returns.
5. After a stop, the fresh instance has lost the page's listeners and state, so
   show the error and require starting again.
6. Build a counter demo and test it in headless Chrome.

Open design choice (item 2): real DOM names, which are familiar and which editors
can type (recommended), or a custom `tsrs` API, which is simpler to build.

Also to settle while building M6:

- There are no module-level variables, so state must live in objects captured by
  the handlers.
- A listener that captures its own element makes a cycle, which is never freed.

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
- Creating closures, walking linked lists and formatting numbers are much slower
  than plain JS (see [Performance](../README.md#performance)).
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
0.15.1, Node 26.13.1, Python 3.9 and Google Chrome. Crate versions are pinned in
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
4. The new example in headless Chrome (`tools/fuzz/page_check.mjs`).
5. `node bench/bench.mjs` if speed could have changed; report slowdowns.
6. Update the README, the decisions table and this file, then commit and push.
