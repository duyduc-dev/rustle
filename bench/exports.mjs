// Benchmarks exports that take arrays: plain JS against the Wasm that tsrs
// builds from the same file, with the cost of copying the arrays included.
//
// usage (from the repository root): node bench/exports.mjs
//
// Each measurement runs in a fresh Node process, so one implementation cannot
// affect how the other is optimized.

import "../types/tsrs-runtime.mjs";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { cpus } from "node:os";
import { fileURLToPath, pathToFileURL } from "node:url";
import { join } from "node:path";

const numbers = (n) => Array.from({ length: n }, (_, i) => (i % 100) / 80 - 1.2);
const words = (n) => Array.from({ length: n }, (_, i) => `word number ${i % 1000}`);

const CASES = ["sum", "flipSigns", "squares", "orbits", "lengths", "sumKept"].flatMap((fn) =>
  [100, 100_000].map((items) => ({ fn, items })),
);
const WARMUP_RUNS = 3;
const TIMED_RUNS = 7;
/** How long one run should take, about, in milliseconds. */
const RUN = 50;

const thisFile = fileURLToPath(import.meta.url);
const root = join(thisFile, "..", "..");

async function load(implementation) {
  if (implementation === "js") return import(pathToFileURL(join(root, "bench", "exports.ts")).href);
  const pkg = join(root, "build", "exports", "pkg");
  const wasm = await import(pathToFileURL(join(pkg, "exports.js")).href);
  wasm.initSync({ module: readFileSync(join(pkg, "exports_bg.wasm")) });
  return wasm;
}

/** Runs one case with one implementation and prints the time of one call. */
async function measure(index, implementation) {
  const { fn, items } = CASES[index];
  const module = await load(implementation);
  const values = (fn === "lengths" ? words : numbers)(items);
  // `sumKept` reads what the program holds, and takes no notice of `values`.
  if (fn === "sumKept") module.store(values);
  const call = module[fn];
  // As many calls in each run as fill the time of one run.
  let calls = 1;
  for (;;) {
    const start = performance.now();
    for (let i = 0; i < calls; i++) call(values);
    if (performance.now() - start >= RUN / 2) break;
    calls *= 2;
  }
  const times = [];
  let result;
  for (let run = 0; run < WARMUP_RUNS + TIMED_RUNS; run++) {
    const start = performance.now();
    for (let i = 0; i < calls; i++) result = call(values);
    const elapsed = performance.now() - start;
    if (run >= WARMUP_RUNS) times.push((elapsed / calls) * 1000);
  }
  // One more call from a fresh array, to compare what each leaves behind.
  const fresh = (fn === "lengths" ? words : numbers)(items);
  const answer = call(fresh);
  console.log(JSON.stringify({ times, answer: answer ?? null, left: fresh }));
}

function main() {
  execFileSync("cargo", ["tsrs", "build", "bench/exports.ts"], { cwd: root, stdio: ["ignore", "ignore", "inherit"] });
  console.log(`\nNode ${process.version} (V8 ${process.versions.v8})`);
  console.log(`${cpus()[0].model}, ${process.platform} ${process.arch}`);
  console.log(`time of one call, median of ${TIMED_RUNS} runs [min-max]\n`);
  console.log("| Call | Plain JS | tsrs Wasm | Result |");
  console.log("|---|---|---|---|");
  CASES.forEach(({ fn, items }, index) => {
    const [js, wasm] = ["js", "wasm"].map((implementation) =>
      JSON.parse(
        execFileSync(process.execPath, ["--no-warnings", thisFile, "--measure", String(index), implementation], {
          maxBuffer: 1 << 28,
        }),
      ),
    );
    if (JSON.stringify([js.answer, js.left]) !== JSON.stringify([wasm.answer, wasm.left])) {
      throw new Error(`${fn} with ${items} items: JS and Wasm differ`);
    }
    const ratio = median(js.times) / median(wasm.times);
    const verdict = ratio >= 1 ? `Wasm ${ratio.toFixed(1)}x faster` : `Wasm ${(1 / ratio).toFixed(1)}x slower`;
    console.log(`| \`${fn}\`, ${items.toLocaleString("en-US")} items | ${summary(js.times)} | ${summary(wasm.times)} | ${verdict} |`);
  });
}

function median(times) {
  return [...times].sort((a, b) => a - b)[Math.floor(times.length / 2)];
}

function summary(times) {
  const shown = (value) => (value >= 100 ? value.toFixed(0) : value.toPrecision(2));
  return `${shown(median(times))} µs [${shown(Math.min(...times))}-${shown(Math.max(...times))}]`;
}

if (process.argv[2] === "--measure") {
  await measure(Number(process.argv[3]), process.argv[4]);
} else {
  main();
}
