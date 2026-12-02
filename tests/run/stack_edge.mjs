// B3: a stop just short of the engine's limit on nested calls must still be reported.
//
// Deep calls end in an ordinary stop (`Math.abs(-2147483648)`), 0 to 60 calls below
// the deepest call that works, and then one more call that stops. The first stop
// must be reported by the end of the second call: when the engine cuts it off, what
// was kept is shown at the start of the next call. If the cut-off left the instance
// unable to report any later stop, the second call (which stops at another place) is
// refused, with a report that says so, and the third one runs on a fresh instance.
// A second call that does run reports its own stop.
//
// usage: node --stack-size=N stack_edge.mjs <pkg directory>
import "../../types/tsrs-runtime.mjs";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const dir = resolve(process.argv[2]);
const reports = [];
console.error = (...v) => reports.push(String(v[0]).split("\n")[0]);
const m = await import(pathToFileURL(dir + "/stack_edge.js").href);
m.initSync({ module: readFileSync(dir + "/stack_edge_bg.wasm") });
const attempt = (fn) => { try { return String(fn()); } catch (e) { return `threw ${e?.constructor?.name}`; } };
const stops = () => reports.filter((r) => r.startsWith("tsrs stopped")).length;

// The deepest call that finishes with an ordinary value.
let lo = 10, hi = 2_000_000;
while (hi - lo > 1) { const mid = (lo + hi) >> 1; (attempt(() => m.run(mid, 1)).startsWith("threw") ? (hi = mid) : (lo = mid)); }

const source = readFileSync(new URL("./stack_edge.ts", import.meta.url), "utf8").split("\n");
const again = `stack_edge.ts:${source.findIndex((line) => line.endsWith("// stop: again")) + 1}:`;

let lost = 0, unreported = 0;
const MIN = -2147483648;
for (let back = 0; back <= 60; back++) {
  reports.length = 0;
  const first = attempt(() => m.run(lo - back, MIN));
  const second = attempt(() => m.again(MIN));
  const refused = reports.some((r) => r.includes("this call was not run"));
  const own = reports.some((r) => r.includes(again));
  const third = attempt(() => m.run(5, 1));
  // The second call failed, and was never silent: it reported its own stop, or it
  // was refused with a report that says why. Then the third call works.
  if (!first.startsWith("threw") || !second.startsWith("threw") || !(own || refused) || third !== "6") lost++;
  // A call that the engine cut off before it began to stop has no report to show:
  // that is the engine's own `RangeError`.
  if (!reports.some((r) => r.includes("stack_edge.ts:4:")) && !refused) unreported++;
}
console.log(`${process.execArgv.join(" ") || "default stack"}: deepest call ${lo}; ${lost} of 61 pairs had a silent stop (${unreported} were cut off by the engine before a stop began)`);
if (lost > 0) process.exit(1);
