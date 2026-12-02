// B3: how often does an ordinary stop just short of the engine's limit on nested
// calls lose its report? Deep calls with a stop at the bottom, 0 to 60 calls below
// the deepest call that works, and then one more call that stops.
//
// usage (from the repository root):
//   cargo tsrs build tools/fuzz/stack_edge.ts
//   for n in 150 300 500 900; do node --stack-size=$n tools/fuzz/stack_edge.mjs build/stack_edge/pkg; done
// SILENT is a stop with no report from tsrs; REPORT is one with it.
import "../../types/tsrs-runtime.mjs";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const dir = resolve(process.argv[2]);
const reports = [];
const printError = console.error;
console.error = (...v) => { if (String(v[0]).startsWith("tsrs stopped")) reports.push(String(v[0]).split("\n")[0]); else reports.push("other:" + String(v[0]).slice(0, 40)); };
const m = await import(pathToFileURL(dir + "/stack_edge.js").href);
m.initSync({ module: readFileSync(dir + "/stack_edge_bg.wasm") });
const kind = (fn) => {
  reports.length = 0;
  try { const r = fn(); return "ok:" + r; }
  catch (e) {
    const name = e?.constructor?.name ?? "?";
    const msg = String(e?.message ?? e).slice(0, 30);
    return (reports.length ? "REPORT" : "SILENT") + ":" + name + ":" + msg;
  }
};
// The deepest call that finishes with an ordinary value.
let lo = 10, hi = 2_000_000;
while (hi - lo > 1) { const mid = (lo + hi) >> 1; (kind(() => m.run(mid, 1)).startsWith("ok") ? (lo = mid) : (hi = mid)); }
const limit = lo;
const rows = {};
for (let back = 0; back <= 60; back++) {
  const first = kind(() => m.run(limit - back, -2147483648));
  const next = kind(() => m.run(5, -2147483648));
  const key = `${first.split(":").slice(0, 2).join(":")} | next ${next.split(":").slice(0, 2).join(":")}`;
  rows[key] = (rows[key] ?? 0) + 1;
}
console.log(JSON.stringify({ stack: process.execArgv.join(" "), limit, rows }));
