// B6: how much memory does a cycle of objects leak, and what does it cost to visit
// every object? (Measured on 2026-12-02: see the B6 row in docs/STATUS.md.)
//
// usage (from the repository root):
//   cargo tsrs build bench/cycles.ts
//   node bench/cycles.mjs build/cycles/pkg
import "../types/tsrs-runtime.mjs";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const dir = resolve(process.argv[2]);
const m = await import(pathToFileURL(dir + "/cycles.js").href);
const wasm = m.initSync({ module: readFileSync(dir + "/cycles_bg.wasm") });
const mb = () => (wasm.memory.buffer.byteLength / 1048576).toFixed(1) + " MB";
const nodes = (depth) => (3 ** (depth + 1) - 1) / 2;
const depth = 5; // 364 nodes per tree
console.log("nodes per tree:", nodes(depth), "| start:", mb());
for (const [name, fn] of [["plain (no parent link)", m.churnPlain], ["cyclic (parent link)", m.churnCyclic]]) {
  const row = [];
  for (const rounds of [1000, 1000, 1000, 1000]) { fn(rounds, depth); row.push(mb()); }
  console.log(name.padEnd(24), "after 1k/2k/3k/4k trees:", row.join("  "));
}

// One full walk over a big tree: about what marking would cost per object.
const time = (f) => { const t = performance.now(); f(); return performance.now() - t; };
for (const d of [9, 10, 11, 12]) {
  m.walkBig(d, 1);
  const base = Math.min(...[1, 2, 3].map(() => time(() => m.walkBig(d, 1))));
  const many = Math.min(...[1, 2, 3].map(() => time(() => m.walkBig(d, 21))));
  const perWalk = (many - base) / 20;
  console.log(`${String(nodes(d)).padStart(8)} nodes: one full walk ${perWalk.toFixed(2)} ms  (${(perWalk * 1e6 / nodes(d)).toFixed(1)} ns per node)`);
}
