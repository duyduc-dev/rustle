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
| M7 developer experience | **planned, waiting for OK** |
| Native and server phase | not to be started until the author says so |

At the end of M6 all fast and end-to-end tests (including the ones in headless
Chrome), `cargo fmt`, `clippy` and `tsc` were clean.

## Next step: M7

Proposed on 2026-11-30. **Not approved or started.**

1. `tsrs watch <file>`: build again when the file changes.
2. `tsrs serve <file>`: watch, serve the build folder, and reload the page after
   each build.
3. Faster rebuilds: measure where the time goes first. Add a quick development
   build without optimization.
4. When `rustc` rejects generated code, show the `.ts` line it came from, using
   the line table that stops already use.
5. Check what `wasm-opt` step `wasm-pack` already runs, then measure file size and
   speed with other settings.

Open design choice (items 1 and 2): only the standard library, which means
checking file times in a loop and writing a very small file server (recommended),
or the `notify` and `tiny_http` crates.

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
- The page support is small: elements, their text, and click listeners. No
  attributes, input values, removal, other events or timers.
- A listener that uses its own element keeps it alive for good.
- DOM-heavy code is slower than plain JS (see [DOM](../README.md#dom)).
- `wasm-bindgen` 0.2.130 lets one old listener run on a replaced instance. tsrs
  guards against it in `rt-web`. Check again when upgrading; the author may want
  to report it upstream.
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
