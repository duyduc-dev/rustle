// Benchmarks plain JS against the Wasm that tsrs builds from the same .ts file.
//
// usage (from anywhere): node bench/bench.mjs [--quick]
//
// With --quick, it measures `tsrs build --quick` instead of the release build.
//
// Each measurement runs in a fresh Node process, so one implementation cannot
// affect how the other is optimized.

import "../types/tsrs-runtime.mjs";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { cpus } from "node:os";
import { fileURLToPath, pathToFileURL } from "node:url";
import { join } from "node:path";

const CASES = [
  { file: "fib", fn: "fib", args: [40] },
  { file: "loops", fn: "leibnizPi", args: [500_000_000] },
  { file: "loops", fn: "sumRemainders", args: [200_000_000] },
  { file: "loops", fn: "fibI32", args: [40] },
  { file: "loops", fn: "sumRemaindersI32", args: [200_000_000] },
  { file: "arrays", fn: "sumArray", args: [5_000] },
  { file: "arrays", fn: "sieve", args: [5_000_000] },
  { file: "arrays", fn: "sortNumbers", args: [1_000_000] },
  { file: "arrays", fn: "multiplyMatrices", args: [300] },
  { file: "objects", fn: "moveParticles", args: [1_000] },
  { file: "objects", fn: "addVectors", args: [10_000_000] },
  { file: "objects", fn: "buildTrees", args: [10] },
  { file: "lists", fn: "walkList", args: [100] },
  { file: "strings", fn: "buildText", args: [10_000_000] },
  { file: "strings", fn: "countLetters", args: [2_000] },
  { file: "strings", fn: "formatNumbers", args: [1_000_000] },
  { file: "callbacks", fn: "pipeline", args: [100_000, 100] },
  { file: "callbacks", fn: "sumWithForEach", args: [100_000, 200] },
  { file: "callbacks", fn: "integrateParabola", args: [50_000_000] },
  { file: "callbacks", fn: "manyClosures", args: [5_000_000] },
  { file: "unions", fn: "sumMixed", args: [100_000, 200] },
  { file: "shapes", fn: "totalArea", args: [1_000, 20_000] },
  { file: "waves", fn: "sumWaves", args: [10_000_000] },
  { file: "waves", fn: "distances", args: [20_000_000] },
  { file: "waves", fn: "powers", args: [10_000_000] },
  { file: "text", fn: "searchText", args: [2_000] },
  { file: "text", fn: "splitAndJoin", args: [200] },
  { file: "text", fn: "replaceText", args: [1_000] },
  { file: "ordering", fn: "sortScattered", args: [10] },
  { file: "ordering", fn: "sortEntries", args: [10] },
  { file: "ordering", fn: "searchNumbers", args: [20_000] },
  { file: "ordering", fn: "copyAndJoin", args: [1_000] },
  { file: "lookups", fn: "countWords", args: [100] },
  { file: "lookups", fn: "churnSet", args: [1_000_000] },
  { file: "lookups", fn: "walkMap", args: [100] },
  { file: "lookups", fn: "parseLines", args: [200] },
  // Many small calls, to measure the cost of moving strings in and out.
  // V8 removes the JS version entirely, so only the Wasm cost is meaningful.
  { file: "strings", fn: "echo", args: ["x".repeat(1000)], repeat: 20_000, boundary: true },
];
const WARMUP_RUNS = 2;
const TIMED_RUNS = 7;

const thisFile = fileURLToPath(import.meta.url);
const root = join(thisFile, "..", "..");

async function load(file, implementation) {
  if (implementation === "js") {
    // Node runs the .ts file directly by stripping the type annotations.
    return import(pathToFileURL(join(root, "examples", `${file}.ts`)).href);
  }
  const pkg = join(root, "build", file, "pkg");
  const wasm = await import(pathToFileURL(join(pkg, `${file}.js`)).href);
  wasm.initSync({ module: readFileSync(join(pkg, `${file}_bg.wasm`)) });
  return wasm;
}

/** Runs one case with one implementation and prints the timings as JSON. */
async function measure(index, implementation) {
  const { file, fn, args, repeat = 1 } = CASES[index];
  const module = await load(file, implementation);
  const times = [];
  let result;
  for (let run = 0; run < WARMUP_RUNS + TIMED_RUNS; run++) {
    const start = performance.now();
    for (let i = 0; i < repeat; i++) result = module[fn](...args);
    const elapsed = performance.now() - start;
    if (run >= WARMUP_RUNS) times.push(elapsed);
  }
  console.log(JSON.stringify({ times, result }));
}

function main() {
  const flags = process.argv.includes("--quick") ? ["--quick"] : [];
  for (const file of new Set(CASES.map((c) => c.file))) {
    execFileSync("cargo", ["tsrs", "build", `examples/${file}.ts`, ...flags], {
      cwd: root,
      stdio: ["ignore", "ignore", "inherit"],
    });
  }

  console.log(`\nNode ${process.version} (V8 ${process.versions.v8})`);
  console.log(`${cpus()[0].model}, ${process.platform} ${process.arch}`);
  console.log(`median of ${TIMED_RUNS} runs after ${WARMUP_RUNS} warm-up runs; min-max in brackets\n`);
  console.log(flags.length ? "quick build\n" : "release build\n");
  console.log("| Benchmark | Plain JS | tsrs Wasm | Result |");
  console.log("|---|---|---|---|");

  CASES.forEach(({ fn, args, repeat, boundary }, index) => {
    const [js, wasm] = ["js", "wasm"].map((implementation) => {
      const output = execFileSync(process.execPath, [thisFile, "--measure", String(index), implementation]);
      return JSON.parse(output);
    });
    if (!Object.is(js.result, wasm.result)) {
      throw new Error(`${fn}: JS returned ${js.result}, Wasm returned ${wasm.result}`);
    }
    const ratio = median(js.times) / median(wasm.times);
    let verdict =
      ratio >= 1 ? `Wasm ${ratio.toFixed(2)}x faster` : `Wasm ${(1 / ratio).toFixed(2)}x slower`;
    if (boundary) {
      verdict = `${((median(wasm.times) / repeat) * 1000).toFixed(1)} µs per Wasm call`;
    }
    const shown = args.map((a) => (typeof a === "string" ? `<${a.length} characters>` : a)).join(", ");
    const label = `\`${fn}(${shown})\`` + (repeat ? ` x ${repeat}` : "");
    console.log(`| ${label} | ${summary(js.times)} | ${summary(wasm.times)} | ${verdict} |`);
  });
}

function median(times) {
  return [...times].sort((a, b) => a - b)[Math.floor(times.length / 2)];
}

function summary(times) {
  const ms = (value) => value.toFixed(0);
  return `${ms(median(times))} ms [${ms(Math.min(...times))}-${ms(Math.max(...times))}]`;
}

if (process.argv[2] === "--measure") {
  await measure(Number(process.argv[3]), process.argv[4]);
} else {
  main();
}
