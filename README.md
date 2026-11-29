# rustle (`tsrs`)

A restricted, statically typed, TypeScript-like language that compiles to Rust,
then to Wasm (browser) and later to a native binary (server).

The full plan is in [docs/BRIEF.md](docs/BRIEF.md).

**Status: M1 (Hello Wasm).** There is no compiler yet. `examples/m1-fib` is
hand-written Rust that proves the Rust → Wasm → browser pipeline works.

## One-time setup

You need [rustup](https://rustup.rs) and Python 3.

```sh
rustup target add wasm32-unknown-unknown
```

Downloads the Rust standard library built for WebAssembly, so `rustc` can
cross-compile to it. `wasm32` is the CPU architecture. `unknown-unknown` means
no particular vendor or operating system.

```sh
brew install wasm-pack
```

Installs `wasm-pack`, which compiles a crate to Wasm and generates the
JavaScript that loads it. Without Homebrew: `cargo install wasm-pack --locked`.

## Run M1

Run every command from the repository root.

### 1. Test

```sh
cargo test
```

Compiles the workspace for your Mac (not for Wasm) and runs all tests. Think
`npm test`.

### 2. Build

```sh
wasm-pack build examples/m1-fib --target web
```

- `build examples/m1-fib`: compile the crate in that folder. Release mode
  (optimized) is the default.
- `--target web`: emit a standard ES module that the browser can `import`
  directly, with no bundler.

The first run also downloads helper tools, so it needs a network connection.

Output goes to `examples/m1-fib/pkg/` (generated, not committed):

| File | What it is |
|---|---|
| `m1_fib_bg.wasm` | The compiled code |
| `m1_fib.js` | JS loader and wrappers. Exports `init` (default) and `fib` |
| `m1_fib.d.ts` | TypeScript types for the loader |
| `m1_fib_bg.wasm.d.ts` | TypeScript types for the raw Wasm exports |
| `package.json` | Lets the folder be consumed as an npm package |

Behind the scenes, `wasm-pack` runs three steps:

1. `cargo build --release --target wasm32-unknown-unknown` (Rust → `.wasm`)
2. `wasm-bindgen` (generates the JS and `.d.ts` files)
3. `wasm-opt` (shrinks and optimizes the `.wasm`)

### 3. Serve

```sh
python3 -m http.server 8080 --bind 127.0.0.1 --directory examples/m1-fib
```

Serves that folder over HTTP. Opening `index.html` as a `file://` URL does not
work, because browsers refuse to load ES modules and fetch `.wasm` from disk.

- `8080`: port.
- `--bind 127.0.0.1`: reachable from your machine only.
- `--directory`: folder to serve.

Stop it with `Ctrl+C`.

### 4. Open

```sh
open http://127.0.0.1:8080
```

The page should show `fib(30) = 832040`. A 404 for `favicon.ico` in the server
log is harmless.

If the page stays on "Loading Wasm...", the `import` failed. Check that you ran
step 2, then look at the browser console.

## Checks

```sh
cargo fmt --all                            # format (like Prettier)
cargo clippy --all-targets -- -D warnings  # lint (like ESLint); warnings fail
```

## Layout

```
Cargo.toml          workspace root (like npm workspaces)
Cargo.lock          exact resolved versions (like package-lock.json), committed
examples/m1-fib/    M1: hand-written fib + HTML page
docs/BRIEF.md       project brief and decisions
```

Compiler crates (`crates/frontend`, `crates/codegen`, ...) are added by the
milestone that first needs them.
