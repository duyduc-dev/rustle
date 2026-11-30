// Benchmarks DOM work in headless Chrome: plain JS against the Wasm that tsrs
// builds from the same file.
//
// usage (from the repository root):
//   cargo tsrs build bench/dom.ts && node bench/dom.mjs
//
// Each measurement loads a fresh page, so one implementation cannot affect the
// other. Layout and painting happen after a call returns and are not counted.

import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { stripTypeScriptTypes } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { browser, testPage } from "../tests/dom/chrome.mjs";

const CASES = [
  { fn: "sameElement", args: [100_000] },
  { fn: "twoElements", args: [100_000] },
  { fn: "createRows", args: [20_000] },
  { fn: "readText", args: [100_000] },
  { fn: "computeAndShow", args: [100_000_000] },
  { fn: "attributes", args: [100_000] },
  { fn: "inputValue", args: [100_000] },
  { fn: "addAndRemove", args: [20_000] },
  // Not a function call: the button that `listen` makes is clicked this often.
  { fn: "listen", args: [], clicks: 100_000 },
];
const WARMUP_RUNS = 2;
const TIMED_RUNS = 7;

const root = join(import.meta.dirname, "..");
const work = mkdtempSync(join(tmpdir(), "tsrs-bench-"));
cpSync(join(root, "build/dom/pkg"), join(work, "build/dom/pkg"), { recursive: true });
writeFileSync(join(work, "tsrs-runtime.mjs"), readFileSync(join(root, "types/tsrs-runtime.mjs")));
writeFileSync(join(work, "dom.mjs"), stripTypeScriptTypes(readFileSync(join(root, "bench/dom.ts"), "utf8")));
writeFileSync(join(work, "dom.html"), testPage("dom", '<div id="host"></div>'));

const chrome = await browser(work);
const shown = (times) => {
  const sorted = [...times].sort((a, b) => a - b);
  const round = (ms) => ms.toFixed(ms < 10 ? 1 : 0);
  return `${round(sorted[sorted.length >> 1])} ms [${round(sorted[0])}-${round(sorted.at(-1))}]`;
};
try {
  console.log("| Benchmark | Plain JS | tsrs Wasm |\n|---|---|---|");
  for (const { fn, args, clicks } of CASES) {
    const cells = [];
    for (const impl of ["js", "wasm"]) {
      await chrome.open(`/dom.html?impl=${impl}`, "() => !!window.test");
      const times = await chrome.inPage((fn, args, clicks, warmups, runs) => {
        const times = [];
        for (let i = 0; i < warmups + runs; i++) {
          if (clicks) window.test.program[fn](...args);
          const button = document.querySelector("button");
          const start = performance.now();
          if (clicks) {
            for (let c = 0; c < clicks; c++) button.click();
          } else {
            window.test.program[fn](...args);
          }
          const ms = performance.now() - start;
          if (i >= warmups) times.push(ms);
        }
        if (window.test.reports.length || window.test.errors.length) throw new Error("the program failed");
        return times;
      }, fn, args, clicks ?? 0, WARMUP_RUNS, TIMED_RUNS);
      cells.push(shown(times));
    }
    console.log(`| \`${fn}(${clicks ? `${clicks} clicks` : args.join(", ")})\` | ${cells.join(" | ")} |`);
  }
} finally {
  chrome.close();
}
process.exit(0);
