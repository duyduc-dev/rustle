// Builds and drops many trees whose nodes refer back to their parents, and checks
// that the Wasm memory stops growing: the cycles must have been freed. The first
// call is allowed its peak, since a cycle is only freed between calls.
//
// usage: node leaks.mjs <pkg directory> <name> <largest growth in MB>
import "../../types/tsrs-runtime.mjs";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [dir, name, limit] = process.argv.slice(2);
const pkg = resolve(dir);
const m = await import(pathToFileURL(join(pkg, `${name}.js`)).href);
const wasm = m.initSync({ module: readFileSync(join(pkg, `${name}_bg.wasm`)) });
const mb = () => wasm.memory.buffer.byteLength / 1048576;

m.keep(4);
m.holdTree(3);
m.churn(1000, 5); // 1,000 trees of 364 nodes: the peak
const start = mb();
for (let i = 0; i < 3; i++) m.churn(1000, 5); // 3,000 more, which free what they make
for (let i = 0; i < 100; i++) m.churn(50, 5); // and many small calls
const growth = mb() - start;
const before = [m.keptCount(), m.keptClimb(), m.callHook()];
console.log(`memory grew ${growth.toFixed(1)} MB (limit ${limit} MB); what is kept: ${before}`);
if (growth > Number(limit)) {
  console.error("the cycles were not freed");
  process.exit(1);
}
// What is in use must be whole.
if (before[0] !== 121 || before[1] !== 4 || before[2] !== 40003) {
  console.error("something in use was damaged");
  process.exit(1);
}
